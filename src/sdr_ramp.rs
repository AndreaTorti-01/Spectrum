//! Smooth "SDR content brightness" changes. Windows jumps straight to whatever level it is given, so a fast slider
//! drag that sends one value per tick skips most of the levels in between. A worker thread walks the level one
//! 4-nit step at a time toward the latest target instead. Every step is a final value: Windows reports a preview
//! (the set request's flag byte 0) as the current level but leaves the screen as it was.

use crate::monitors::{self, Monitor};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::Duration;

/// Raw units per slider step (4 nits; 1000 units = 80 nits).
pub const RAW_STEP: u32 = 50;
/// Time between steps: a set takes about 1 ms, the full 80..480 range about 0.4 s, and every level reaches the
/// screen.
const STEP_INTERVAL: Duration = Duration::from_millis(4);

/// The next level on the way from `current` to `target`: one step, landing on the step grid (multiples of
/// [`RAW_STEP`]) when `current` is off it, and never past `target`.
pub fn next_level(current: u32, target: u32) -> u32 {
    if current < target {
        let up = (current / RAW_STEP + 1) * RAW_STEP;
        up.min(target)
    } else if current > target {
        let down = current.div_ceil(RAW_STEP).saturating_sub(1) * RAW_STEP;
        down.max(target)
    } else {
        target
    }
}

struct Job {
    monitor: Monitor,
    target: u32,
    /// Bumped by every request, so a waiter knows whether its request was replaced.
    generation: u64,
}

#[derive(Default)]
struct State {
    job: Option<Job>,
    generation: u64,
    /// Generation of the last request the worker finished.
    done: u64,
    /// Error of the last finished request.
    error: Option<String>,
}

struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

fn shared() -> &'static Shared {
    static SHARED: OnceLock<Shared> = OnceLock::new();
    SHARED.get_or_init(|| {
        std::thread::Builder::new()
            .name("sdr-ramp".into())
            .spawn(worker)
            .expect("spawn sdr-ramp thread");
        Shared {
            state: Mutex::new(State::default()),
            wake: Condvar::new(),
        }
    })
}

fn lock(s: &Shared) -> std::sync::MutexGuard<'_, State> {
    s.state.lock().unwrap_or_else(|e| e.into_inner())
}

fn submit(m: &Monitor, nits: f64) -> u64 {
    let s = shared();
    let mut st = lock(s);
    st.generation += 1;
    let generation = st.generation;
    st.job = Some(Job {
        monitor: m.clone(),
        target: monitors::sdr_white_nits_to_raw(monitors::round_sdr_white_nits(nits)),
        generation,
    });
    s.wake.notify_all();
    generation
}

/// Starts moving the SDR content brightness toward `nits` and returns at once. A later call replaces the
/// target; the walk continues from wherever it is.
pub fn preview(m: &Monitor, nits: f64) {
    submit(m, nits);
}

/// Moves the SDR content brightness to `nits` through every step and waits until it is there (or a newer
/// request replaced this one).
pub fn set(m: &Monitor, nits: f64) -> Result<(), String> {
    let generation = submit(m, nits);
    let s = shared();
    let mut st = lock(s);
    while st.done < generation && st.generation == generation {
        st = s.wake.wait(st).unwrap_or_else(|e| e.into_inner());
    }
    match (&st.error, st.done >= generation) {
        (Some(e), true) => Err(e.clone()),
        _ => Ok(()),
    }
}

fn worker() {
    let s = shared();
    // Level last sent, per monitor (adapter, target). Read from Windows when a walk starts, since the
    // Settings slider may have moved it in the meantime.
    let mut current: Option<((u32, i32, u32), u32)> = None;
    let mut walking = false;
    loop {
        let (monitor, target, generation) = {
            let mut st = lock(s);
            while st.job.is_none() {
                walking = false;
                st = s.wake.wait(st).unwrap_or_else(|e| e.into_inner());
            }
            let j = st.job.as_ref().expect("job");
            (j.monitor.clone(), j.target, j.generation)
        };
        let key = (monitor.adapter.low, monitor.adapter.high, monitor.target_id);
        let from = match current {
            Some((k, level)) if walking && k == key => level,
            _ => monitors::sdr_white_raw(&monitor).unwrap_or(target),
        };
        walking = true;
        let level = next_level(from, target);
        let result = if level == from {
            Ok(())
        } else {
            monitors::set_sdr_white_raw(&monitor, level)
        };
        current = Some((key, level));
        if level == target || result.is_err() {
            let mut st = lock(s);
            if st.job.as_ref().is_some_and(|j| j.generation == generation) {
                st.job = None;
                st.done = generation;
                st.error = result.err();
                s.wake.notify_all();
            }
            // A newer request arrived meanwhile: keep walking toward it.
            continue;
        }
        std::thread::sleep(STEP_INTERVAL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_one_grid_level_at_a_time() {
        assert_eq!(next_level(1000, 1200), 1050);
        assert_eq!(next_level(1200, 1000), 1150);
        assert_eq!(next_level(1000, 1000), 1000);
        assert_eq!(next_level(1000, 1030), 1030, "never past the target");
        assert_eq!(next_level(1030, 1000), 1000);
    }

    #[test]
    fn off_grid_levels_land_on_the_grid() {
        assert_eq!(next_level(1010, 2000), 1050);
        assert_eq!(next_level(1010, 0), 1000);
        assert_eq!(next_level(0, 100), 50);
    }

    #[test]
    fn a_walk_visits_every_level() {
        let mut level = 1000;
        let mut seen = vec![level];
        while level != 6000 {
            level = next_level(level, 6000);
            seen.push(level);
        }
        assert_eq!(seen.len(), 101);
        assert!(seen.windows(2).all(|w| w[1] - w[0] == RAW_STEP));
    }
}
