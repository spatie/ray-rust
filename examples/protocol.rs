//! Send the PHP compatibility scenario to a capture server on the supplied port.

#[path = "../tests/common/scenario.rs"]
mod scenario;

use spatie_ray::{Client, Config};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::args().nth(1).ok_or("port required")?.parse()?;
    let client = Client::new(
        Config::default()
            .host("127.0.0.1")
            .port(port)
            .throws(true)
            .project("Protocol"),
    );
    scenario::send(&client)?;
    Ok(())
}
