# Blood MaxMind DB Reader

A [Blood](https://github.com/anomalyco/blood) library that looks up IP addresses
in GeoIP2, GeoLite2, and other MaxMind DB files.

This library is in early development, and the API can change.

## Usage

The library is not published yet. To use it, put a copy next to your package,
and declare both in a `workspace.blood` file in their common directory:

```blood
Workspace { members: ["my-app", "maxminddb-blood"] }
```

Then add the library to your `package.blood` with file access, and run
`blood pkg lock`:

```blood
deps: [Dep { name: "maxminddb", caps: [.Fs] }]
```

Derive `maxminddb.Record` for a struct with the fields that you need. The reader
skips the rest of the record without copying it.

```blood
@derive(maxminddb.Record)
pub struct Country { pub iso_code: Option<str> }

@derive(maxminddb.Record)
pub struct CountryRecord { pub country: Option<Country> }

let reader = maxminddb.Reader.open("GeoLite2-City.mmdb")?
let result = reader.lookup(std.sys.IpAddr.parse("89.160.20.128")?)?
let record = result.decode<CountryRecord>()?
```

`decode` returns `.None` if the database has no record for the address.
`result.network()` gives the network that the result applies to, also when there
is no record. [`examples/lookup`](examples/lookup/main.blood) is a complete
program:

```sh
blood run lookup.main -- GeoLite2-City.mmdb 89.160.20.128
```

### One value

`decode_path` reads one value and skips the others. It returns `.None` if the
path does not exist.

```blood
let code = result.decode_path<str>([.Key("country"), .Key("iso_code")])?
let last = result.decode_path<str>([.Key("subdivisions"), .IndexFromEnd(0), .Key("iso_code")])?
```

### GeoIP2 and GeoLite2 records

`maxminddb.geoip2` has a type for each GeoIP2 and GeoLite2 database, for example
`Country`, `City`, `Enterprise`, `Isp` and `Asn`.

```blood
if result.decode<maxminddb.geoip2.City>()? is .Some(city) {
    let name = city.city.names.english ?? "unknown"
    let code = city.country.iso_code ?? "unknown"
}
```

### Record fields

- A missing `Option` field is `.None`.
- A missing field with a default uses the default.
- Any other missing field is an error.
- Keys without a field are skipped.
- `@maxminddb.Record(rename: "pt-BR")` on a field sets its key in the database.

A field can be a `bool`, a number, a `str`, a `maxminddb.Blob`, a `Vec`, a
`std.BTreeMap<str, T>`, or another record. `Blob` holds a bytes value. `uint.U128` holds
the largest unsigned integers.

### Limits

These limits keep a corrupt database from using too much time or memory. Each
call to `decode` or `decode_path` can read up to:

- 65,536 values
- 2 MiB of strings and bytes
- 512 levels of nesting, or 128 levels in a value that it skips

### Differences from maxminddb-rust

- Records own their strings. They do not borrow from the database.
- `Reader.open` reads the whole file into memory. Memory mapping is not
  available yet.
- Iterating over networks and verifying a database are not available yet.
- Enums cannot derive `Record`.
- Any `build_epoch` is accepted.
- Subdivisions have no limit of 32 entries. The limits above still apply.

## Development

Install [mise](https://mise.jdx.dev/), then run:

```sh
git submodule update --init
mise trust
mise install --locked
mise exec -- blood pkg fetch
mise exec -- blood test
mise exec -- precious lint --all
```

mise installs Blood, Clang, and the lint tools.

## License

[ISC](LICENSE)
