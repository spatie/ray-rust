use super::Ray;
use crate::{Error, Origin, Payload, json};
use std::time::{Duration, Instant};

impl Ray {
    pub(super) fn map_path(&self, path: &str) -> String {
        if let Some((remote, local)) = &self.client.config.paths
            && let Some(suffix) = path.strip_prefix(remote)
        {
            return format!("{local}{suffix}");
        }
        path.into()
    }

    /// Send custom protocol payloads with the current source location and entry UUID.
    #[track_caller]
    pub fn send_request(self, payloads: &[Payload]) -> Result<Self, Error> {
        if payloads.is_empty() || !self.can_send {
            return Ok(self);
        }
        let mut origin = Origin::caller();
        origin.file = self.map_path(&origin.file);
        let (project, rate_limited, notify) = {
            let mut state = self.client.state()?;
            if !state.enabled {
                drop(state);
                return Ok(self);
            }
            if let Some(key) = &self.limit_origin
                && let Some((count, limit)) = state.limits.get_mut(key)
            {
                if *limit > 0 && *count >= *limit as usize {
                    drop(state);
                    return Ok(self);
                }
                *count += 1;
            }
            let now = Instant::now();
            while state
                .recent
                .front()
                .is_some_and(|hit| now.duration_since(*hit) >= Duration::from_secs(1))
            {
                state.recent.pop_front();
            }
            let limited = state.max.is_some_and(|max| state.hits >= max)
                || state
                    .per_second
                    .is_some_and(|max| state.recent.len() >= max);
            let notify = limited && !state.notified;
            state.notified = limited;
            if !limited {
                state.hits += 1;
                state.recent.push_back(now);
            }
            (state.project.clone(), limited, notify)
        };
        let notification;
        let (payloads, meta) = if rate_limited {
            if !notify {
                return Ok(self);
            }
            notification = [Payload::custom(
                "Rate limit has been reached...",
                "Rate limit",
            )];
            (notification.as_slice(), json!([]))
        } else {
            (
                payloads,
                json!({"project_name": project, "ray_package_version": env!("CARGO_PKG_VERSION"), "language": "rust"}),
            )
        };
        let payloads: Vec<_> = payloads
            .iter()
            .map(|payload| {
                json!({
                    "type": payload.kind, "content": payload.content, "origin": origin,
                })
            })
            .collect();
        let request = json!({"uuid": self.uuid, "payloads": payloads, "meta": meta});
        match self.client.post(&request) {
            Err(error) if self.client.config.throws => Err(error),
            _ => Ok(self),
        }
    }
}
