use core::{
    sync::atomic::{AtomicUsize, Ordering},
    time::Duration,
};

use lv_bevy_ecs::{
    functions::{lv_init, lv_tick_inc, lv_timer_handler},
    timers::Timer,
    widgets::LvglWorld,
};

static RUNS: AtomicUsize = AtomicUsize::new(0);

// Building the timer in a separate stack frame lets later calls reuse the
// frame, so a pointer into it would read whatever is there now.
#[inline(never)]
fn make_timer(world: &mut LvglWorld) -> Timer {
    let mut timer = Timer::new(world, Duration::from_millis(10)).unwrap();
    timer.add_systems(|| {
        RUNS.fetch_add(1, Ordering::SeqCst);
    });
    timer
}

#[test]
fn timer_runs_its_systems() {
    lv_init();
    let mut world = LvglWorld::default();
    let timer = make_timer(&mut world);
    world.spawn(timer);

    for _ in 0..3 {
        lv_tick_inc(20);
        lv_timer_handler();
    }

    assert_eq!(RUNS.load(Ordering::SeqCst), 3);
}
