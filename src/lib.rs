#![doc = include_str!("../README.md")]

mod client;
mod error;
mod payload;
mod ray;

pub use client::{Client, Config};
pub use error::{ConfigError, Error, XmlError};
pub use payload::{Frame, Origin, Payload};
pub use ray::Ray;
pub use serde_json::{Value, json};

#[doc(hidden)]
pub use serde_json::to_value;

/// Send values to Ray, capturing the invocation's file and line number.
///
/// With no arguments this returns a fresh [`Ray`] handle. With arguments it
/// sends one payload per value and returns `Result<Ray, Error>`. Expressions
/// are evaluated once. Values must implement [`serde::Serialize`]. Transport
/// errors are ignored by default; use [`Config::throws`] to report them.
///
/// ```rust
/// # fn main() -> Result<(), spatie_ray::Error> {
/// use spatie_ray::ray;
/// ray!("Hello world", true)?.green()?.label("Example")?;
/// # Ok(())
/// # }
/// ```
#[macro_export]
macro_rules! ray {
    () => { $crate::Ray::new() };
    (client: $client:expr, $($value:expr),+ $(,)?) => {{
        (|| -> ::std::result::Result<$crate::Ray, $crate::Error> {
            let values = [$($crate::to_value(&$value)?),+];
            $client.ray().send_many(&values)
        })()
    }};
    ($($value:expr),+ $(,)?) => {{
        (|| -> ::std::result::Result<$crate::Ray, $crate::Error> {
            let values = [$($crate::to_value(&$value)?),+];
            $crate::Ray::new().send_many(&values)
        })()
    }};
}

#[cfg(doctest)]
mod guide {
    include!(concat!(env!("OUT_DIR"), "/documentation.rs"));
}
