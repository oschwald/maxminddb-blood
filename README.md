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

### Iterating over networks

`networks` gives the networks that have a record, in the order of their
addresses. By default, it skips IPv6 aliases of IPv4 networks. `within` does the
same for a range.

```blood
let networks = reader.within(maxminddb.Network.parse("89.160.20.0/24")?, maxminddb.WithinOptions {})?
while networks.next()? is .Some(result) {
    let network = result.network().text()
    let code = result.decode_path<str>([.Key("country"), .Key("iso_code")])?
}
```

Each result borrows from `networks`, so use it before the next call. A range
inside a larger network gives that whole network. If the tree of an IPv6
database ends before its IPv4 part, an IPv4 range gives an IPv6 network.

`WithinOptions` has three fields, which are `false` by default:

- `include_aliased_networks` also visits the IPv4 part of the tree through other
  IPv6 prefixes, such as `::ffff:0:0/96` and `2002::/16`. This gives IPv6
  networks. A range that starts below such a prefix gives them even without this
  option.
- `include_networks_without_data` also gives networks that have no record.
- `skip_empty_values` skips records that are an empty map or array.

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

### Limits

These limits keep a corrupt database from using too much time or memory. Each
call to `decode` or `decode_path` can read up to:

- 65,536 values
- 2 MiB of strings and bytes
- 128 levels of nesting, and 128 more in a value that it skips

The first two limits start at the first map or array. A string or bytes value
that is not in one can be larger than 2 MiB. Values that the reader skips, and
the first 32 bytes of each key in a struct, do not count toward the 2 MiB.

An iteration can visit 128 times as many tree nodes as the database has, or
1,048,576 if that is more. Then `next` gives an error and the iteration ends.
One call to `next` can use all of these visits, so it can take long in a large
corrupt database.

### Differences from maxminddb-rust

- Records own their strings. They do not borrow from the database.
- `Reader.open` reads the whole file into memory. Memory mapping is not
  available yet.
- `Networks` is not a `std.Iter`, which cannot give values that borrow. Call
  `next` in a loop. There is no `next_with_budget`.
- Decoding stops at 128 levels of nesting, not 512. A map, an array and a
  pointer are one level each.
- Verifying a database is not available yet.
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
