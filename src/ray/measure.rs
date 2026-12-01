use super::Ray;
use crate::{Error, Origin, Payload, json};
use std::time::{Duration, Instant};

impl Ray {
    /// Count calls at this source location, updating a single entry.
    #[track_caller]
    pub fn count(self) -> Result<Self, Error> {
        self.count_named("")
    }

    /// Count calls with a shared name and update the counter's existing entry.
    #[track_caller]
    pub fn count_named(mut self, name: &str) -> Result<Self, Error> {
        let origin = Origin::caller();
        let key = if name.is_empty() {
            format!("{}:{}", origin.file, origin.line_number)
        } else {
            name.into()
        };
        let times = {
            let mut state = self.client.state()?;
            let (uuid, times) = state
                .counters
                .entry(key)
                .or_insert_with(|| (self.uuid.clone(), 0));
            *times += 1;
            self.uuid.clone_from(uuid);
            *times
        };
        let name = if name.is_empty() {
            String::new()
        } else {
            format!("`{name}` ")
        };
        self.send_custom(
            &format!(
                "Called {name}{times} {}.",
                if times == 1 { "time" } else { "times" }
            ),
            "Count",
        )
    }

    /// Read a named counter, returning zero if it has not been used.
    pub fn counter_value(&self, name: &str) -> Result<u64, Error> {
        Ok(self
            .client
            .state()?
            .counters
            .get(name)
            .map_or(0, |(_, count)| *count))
    }

    /// Reset this session's counters.
    pub fn clear_counters(self) -> Result<Self, Error> {
        self.client.state()?.counters.clear();
        Ok(self)
    }

    /// Start or lap a named timer; an empty name uses "default".
    /// Durations use milliseconds. Memory-usage fields are zero.
    #[track_caller]
    pub fn measure(self, name: &str) -> Result<Self, Error> {
        let name = if name.is_empty() { "default" } else { name };
        let now = Instant::now();
        let (new, total, lap) = {
            let mut state = self.client.state()?;
            let new = !state.timers.contains_key(name);
            let (start, previous) = state.timers.entry(name.into()).or_insert((now, now));
            let total = now.duration_since(*start);
            let lap = now.duration_since(*previous);
            *previous = now;
            (new, total, lap)
        };
        self.send_request(&[measure_payload(name, new, total, lap)])
    }

    /// Run a closure and display the elapsed time. Panics are not caught.
    #[track_caller]
    pub fn measure_with(self, callback: impl FnOnce()) -> Result<Self, Error> {
        let start = Instant::now();
        callback();
        let elapsed = start.elapsed();
        self.send_request(&[measure_payload("closure", false, elapsed, elapsed)])
    }

    /// Reset a timer. An empty name resets all timers.
    pub fn stop_time(self, name: &str) -> Result<Self, Error> {
        if name.is_empty() {
            self.client.state()?.timers.clear();
        } else {
            self.client.state()?.timers.remove(name);
        }
        Ok(self)
    }
}

fn measure_payload(name: &str, new: bool, total: Duration, lap: Duration) -> Payload {
    Payload::new(
        "measure",
        json!({
            "name": name, "is_new_timer": new,
            "total_time": total.as_secs_f64() * 1000.0,
            "max_memory_usage_during_total_time": 0,
            "time_since_last_call": lap.as_secs_f64() * 1000.0,
            "max_memory_usage_since_last_call": 0,
        }),
    )
}
