use super::*;
use rsemu_core::props::Value;
use rsemu_core::state::{MachineShape, Migrations, StateReader, StateWriter};

#[test]
fn cycles_defaults_to_setup_and_access_and_refuses_zero() {
    let b = ApbBridge::new(&Props::new()).expect("no properties");
    assert_eq!(b.shared.cycles, 2);
    assert!(ApbBridge::new(&Props::new().with("cycles", Value::Uint(0))).is_err());
    assert!(ApbBridge::new(&Props::new().with("cycles", Value::Uint(3))).is_ok());
}

#[test]
fn it_publishes_a_bridge_and_nothing_else() {
    let b = ApbBridge::with_cycles(2);
    let export = b.export(ExportId::BUS_BRIDGE).expect("a bridge");
    let handle = export.opaque().expect("opaque");
    assert!(Arc::clone(handle).downcast::<BridgePort>().is_ok());
    assert!(b.export(ExportId::CLOCK_TREE).is_none());
}

fn snapshot(d: &ApbBridge) -> alloc::vec::Vec<u8> {
    let mut shape = MachineShape::new();
    shape.add_device("apb1", CLASS.name).expect("a fresh shape");
    let mut w = StateWriter::new(shape);
    {
        let mut chunk = w
            .chunk("apb1", CLASS.name, CLASS.version)
            .expect("one chunk");
        d.save(&mut chunk).expect("it saves");
    }
    w.to_vec().expect("a snapshot")
}

#[test]
fn a_snapshot_round_trips_to_an_identical_chunk() {
    let b = ApbBridge::with_cycles(2);
    b.advance_to(1234);
    b.shared.busy_until.store(1237, Ordering::Relaxed);
    let first = snapshot(&b);
    let other = ApbBridge::with_cycles(2);
    let reader = StateReader::new(&first).expect("a snapshot");
    let chunk = reader
        .load("apb1", CLASS.name, CLASS.version, &Migrations::new())
        .expect("the chunk is there");
    other.load(&mut chunk.reader()).expect("it loads");
    assert_eq!(snapshot(&other), first, "identical bytes");
    assert_eq!(other.current_tick(), 1234);
}

#[test]
fn posted_writes_defaults_to_true_and_can_be_turned_off() {
    let b = ApbBridge::new(&Props::new()).expect("no properties");
    assert!(b.shared.posted_writes);
    let b =
        ApbBridge::new(&Props::new().with("posted-writes", Value::Bool(false))).expect("a bool");
    assert!(!b.shared.posted_writes);
    assert_eq!(b.shared.cycles, 2);
    assert!(ApbBridge::new(&Props::new().with("posted-writes", Value::Uint(0))).is_err());
}

/// What a master waits for, in `PCLK` edges past where it stands.
fn wait(now: u64, busy: u64, write: bool, posted: bool) -> u64 {
    let (_, until) = transfer(now, busy, 2, write, posted);
    until.saturating_sub(now)
}

#[test]
fn a_read_costs_setup_and_access_from_the_next_edge() {
    // Idle bridge at tick 10: SETUP on 11, ACCESS to 13.
    assert_eq!(transfer(10, 0, 2, false, true), (13, 13));
    assert_eq!(wait(10, 0, false, true), 3);
    // Behind a transfer in flight to 20: it starts there.
    assert_eq!(transfer(10, 20, 2, false, true), (22, 22));
}

#[test]
fn a_posted_write_costs_nothing_on_an_idle_bridge_and_a_waiting_one_the_transfer() {
    // Posted: the bridge is busy to 13, the master carries on at once.
    assert_eq!(transfer(10, 0, 2, true, true), (13, 0));
    assert_eq!(wait(10, 0, true, true), 0);
    // A posted write behind one in flight waits only for that one.
    assert_eq!(wait(10, 20, true, true), 10);
    // Waiting (a Cortex-M0+): a write costs what a read does, its whole
    // transfer, at least SETUP + ACCESS.
    assert_eq!(transfer(10, 0, 2, true, false), (13, 13));
    assert_eq!(wait(10, 0, true, false), wait(10, 0, false, false));
    assert!(wait(10, 0, true, false) >= 2);
    assert_eq!(wait(10, 20, true, false), 12);
}

/// An APB transfer on a divided clock, both with a live CPU view and
/// with a second runnable sharing the same oscillator (e.g. DMA).
#[cfg(feature = "std")]
#[test]
fn posted_writes_and_reads_charge_the_cpu_on_the_right_edge() {
    use rsemu_core::clock::{ClockForest, Rational};
    use rsemu_core::sched::{
        Budget, Consumed, LazyDevice, Runnable, Scheduler, SchedulerConfig, TickCursor,
    };
    use rsemu_core::space::RequesterId;
    use std::sync::OnceLock;

    struct Clock(Arc<Shared>);
    impl LazyDevice for Clock {
        fn current_tick(&self) -> u64 {
            self.0.tick.load(Ordering::Relaxed)
        }

        fn advance_to(&mut self, tick: u64) {
            self.0.tick.fetch_max(tick, Ordering::Relaxed);
        }
    }

    struct Master(Arc<Shared>, Arc<OnceLock<TickCursor>>);
    impl Runnable for Master {
        fn run(&mut self, budget: Budget) -> Consumed {
            let cursor = self.1.get().unwrap();
            let start = cursor.anchor();
            let attrs = MemAttrs::DEFAULT.with_requester(RequesterId(1));
            // At CPU tick 41 the bridge is at tick 10. The first
            // write ends at 13 and the second queues behind it to 15.
            cursor.set(start + 41);
            self.0.charge(attrs, true);
            assert_eq!(cursor.take_stall(), 0);
            cursor.set(start + 42);
            self.0.charge(attrs, true);
            assert_eq!(cursor.take_stall(), start + 52);
            // The read now waits through the second write and ends at 17.
            cursor.set(start + 52);
            self.0.charge(attrs, false);
            assert_eq!(cursor.take_stall(), start + 68);
            Consumed::new(budget.ticks)
        }
    }

    struct Peer;
    impl Runnable for Peer {
        fn run(&mut self, budget: Budget) -> Consumed {
            Consumed::new(budget.ticks)
        }
    }

    for shared in [false, true] {
        let mut forest = ClockForest::new();
        let osc = forest
            .add_oscillator("clk", Rational::integer(100_000_000))
            .unwrap();
        let core = forest.add_domain("cpu", osc, 1, 1).unwrap();
        let pclk = forest.add_domain("apb", osc, 1, 4).unwrap();
        let mut scheduler = Scheduler::new(forest, SchedulerConfig::default());
        let bridge = ApbBridge::with_cycles(2);
        bridge.shared.charge(MemAttrs::DEFAULT, false);
        assert_eq!(bridge.shared.busy_until.load(Ordering::Relaxed), 0);
        let id = scheduler.add_lazy_device(pclk, Box::new(Clock(bridge.shared.clone())));
        bridge.attach_lazy(scheduler.lazy_handle(id).unwrap());
        let cursor = Arc::new(OnceLock::new());
        let cpu = scheduler.add_runnable(
            core,
            Box::new(Master(bridge.shared.clone(), cursor.clone())),
        );
        scheduler.bind_requester(cpu, 1).unwrap();
        cursor.set(scheduler.runnable_cursor(cpu).unwrap()).unwrap();
        if shared {
            scheduler.add_runnable(core, Box::new(Peer));
        }
        for _ in 0..3 {
            scheduler.run_quantum().unwrap();
        }
    }
}
