# Blood MaxMind DB Reader

A [Blood](https://github.com/anomalyco/blood) library that looks up IP addresses
in GeoIP2, GeoLite2, and other MaxMind DB files.

This library is in early development, and the API can change.

## Usage

Add the library to your `package.blood` with file access. Use the commit that you
want as `rev`:

```blood
deps: [Dep {
    name: "maxminddb"
    source: .Git { url: "https://github.com/oschwald/maxminddb-blood", rev: "COMMIT", path: "maxminddb" }
    caps: [.Fs]
}]
```

Then run `blood pkg lock`.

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

`decode_path` reads one value and skips the others. It returns `.None` if a map
does not have the key or an array does not have the index. A path that uses a
key on an array, or an index on a map, is an error.

```blood
let code = result.decode_path<str>([.Key("country"), .Key("iso_code")])?
let last = result.decode_path<str>([.Key("subdivisions"), .IndexFromEnd(0), .Key("iso_code")])?
```

### GeoIP2 and GeoLite2 records

`maxminddb.geoip2` has these types: `Country`, `City`, `Enterprise`, `Isp`,
`ConnectionType`, `AnonymousIp`, `DensityIncome`, `Domain` and `Asn`. For other
databases, derive `Record` for your own struct.

```blood
if result.decode<maxminddb.geoip2.City>()? is .Some(city) {
    let name = city.city.names.english ?? "unknown"
    let code = city.country.iso_code ?? "unknown"
}
```

### Record fields

- A missing field with a default uses the default.
- A missing `Option` field without a default is `.None`.
- Any other missing field is an error.
- Keys without a field are skipped.
- `@maxminddb.Record(rename: "pt-BR")` on a field sets its key in the database.

A field can have one of these types:

- `bool`, `str`, `f32`, `f64` or `i32`
- `u8`, `u16`, `u32`, `u64` or `uint.U128`
- `maxminddb.Blob`, for a bytes value
- `Vec<T>` or `std.BTreeMap<str, T>`
- another record

### Borrowed records

`decode_view` leaves the text in the database instead of copying it. It takes a
type that derives `RecordView`, such as `maxminddb.geoip2.view.City`. The
compiler refuses code that keeps the record longer than the reader.

```blood
@derive(maxminddb.RecordView)
struct CountryView {
    iso_code: Option<maxminddb.Text>,
    geoname_id: Option<u32>,
}

if result.has_data() {
    let city = result.decode_view<maxminddb.geoip2.view.City>()?
    if city.country.iso_code is .Some(code) {
        let in_sweden = code.is("SE")
        let owned = code.to_str()
    }
}
```

`decode_view` fails if the database has no record for the address, so check
`has_data` first. For a `City` record it is not faster than `decode`, because
Blood stores strings of up to 23 bytes without allocating.

### Limits

These limits keep a corrupt database from using too much time or memory. Each
call to `decode`, `decode_view` or `decode_path` can read up to:

- 65,536 values
- 2 MiB of strings and bytes
- 512 levels of nesting, or 128 levels in a value that it skips

The first two limits start at the first map or array. A string or bytes value
that is not in one can be larger than 2 MiB. Values that the reader skips, and
the first 32 bytes of each key in a struct, do not count toward the 2 MiB.

### Differences from maxminddb-rust

- Text in a borrowed record is a `maxminddb.Text`, not a `str`.
- `Reader.open` reads the whole file into memory. Memory mapping is not
  available yet.
- Iterating over networks and verifying a database are not available yet.
- Enums cannot derive `Record`.
- Any `build_epoch` is accepted.
- A database without a `description` opens.
- A database that repeats an unknown metadata key does not open.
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
