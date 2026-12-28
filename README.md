# Blood MaxMind DB Reader

A [Blood](https://github.com/anomalyco/blood) library that looks up IP addresses
in GeoIP2, GeoLite2, and other MaxMind DB files.

This library is in early development. It has no public API yet.

## Development

Install [mise](https://mise.jdx.dev/), then run:

```sh
git submodule update --init
mise trust
mise install --locked
mise exec -- blood test
mise exec -- precious lint --all
```

mise installs Blood, Clang, and the lint tools.

## License

[ISC](LICENSE)
