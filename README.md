# Send debug output from Rust to Ray

[![Latest version on crates.io](https://img.shields.io/crates/v/spatie-ray.svg?style=flat-square)](https://crates.io/crates/spatie-ray)
[![Tests](https://img.shields.io/github/actions/workflow/status/spatie/ray-rust/ci.yml?branch=main&style=flat-square)](https://github.com/spatie/ray-rust/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](https://github.com/spatie/ray-rust/blob/main/LICENSE.md)
[![Total downloads](https://img.shields.io/crates/d/spatie-ray.svg?style=flat-square)](https://crates.io/crates/spatie-ray)

Send debug output from any Rust application to [Ray](https://myray.app), the desktop debugging app from Spatie.

```rust
# fn main() -> Result<(), spatie_ray::Error> {
use spatie_ray::{ray, json};

ray!("Hello world")?;
ray!(json!({"a": 1, "b": 2}))?.red()?;
ray!("John", "Paul", "George", "Ringo")?.label("Beatles")?;
# Ok(())
# }
```

## Support us

[<img src="https://spatie.be/github-ad-image/ray-rust.jpg" width="419px" />](https://spatie.be/github-ad-click/ray-rust)

We invest a lot of resources into creating [best in class open source packages](https://spatie.be/open-source). You can support us by [buying one of our paid products](https://spatie.be/open-source/support-us).

We highly appreciate you sending us a postcard from your hometown, mentioning which of our package(s) you are using. You'll find our address on [our contact page](https://spatie.be/about-us). We publish all received postcards on [our virtual postcard wall](https://spatie.be/open-source/postcards).

## Documentation

All documentation is available [on our documentation site](https://spatie.be/docs/ray-rust/v1/introduction).

You can install the package with Cargo:

```sh
cargo add spatie-ray
```

## Testing

```sh
cargo test --locked --all-targets --all-features
cargo test --locked --doc --all-features
```

## Changelog

Please see [CHANGELOG](CHANGELOG.md) for more information on what has changed recently.

## Contributing

Please see [CONTRIBUTING](CONTRIBUTING.md) for details.

## Security vulnerabilities

Please review [our security policy](SECURITY.md) on how to report security vulnerabilities.

## Credits

- [Freek Van der Herten](https://github.com/freekmurze)
- [spatie/ray contributors](https://github.com/spatie/ray/graphs/contributors)
- [All contributors](https://github.com/spatie/ray-rust/graphs/contributors)

## License

The MIT License (MIT). See [LICENSE.md](https://github.com/spatie/ray-rust/blob/main/LICENSE.md).
