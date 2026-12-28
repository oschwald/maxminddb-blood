//! Writes `expected/*.json`: the network and record that maxminddb-rust gives
//! for the first address of each network in the test data's source files.

use std::collections::BTreeSet;
use std::error::Error;
use std::fs;
use std::net::IpAddr;
use std::path::Path;

use maxminddb::{geoip2, Reader};
use serde::Serialize;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct Case<T> {
    ip: IpAddr,
    network: String,
    record: Option<T>,
}

/// Writes the file for one record type. A macro, because the record types borrow
/// from the reader.
macro_rules! write_cases {
    ($name:literal, $database:literal, $record:ty) => {{
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let data = root.join("../../test-data");
        let database = data.join(concat!("test-data/", $database, ".mmdb"));
        let reader = Reader::open_readfile(database)?;
        let mut lines = Vec::new();
        for ip in addresses(&data.join(concat!("source-data/", $database, ".json")))? {
            let result = reader.lookup(ip)?;
            let case = Case {
                ip,
                network: result.network()?.to_string(),
                record: result.decode::<$record>()?,
            };
            lines.push(serde_json::to_string(&case)?);
        }
        let json = format!("[\n{}\n]\n", lines.join(",\n"));
        fs::write(root.join(concat!("expected/", $name, ".json")), json)?;
    }};
}

fn main() -> Result<()> {
    write_cases!("country", "GeoIP2-Country-Test", geoip2::Country);
    write_cases!("city", "GeoIP2-City-Test", geoip2::City);
    write_cases!("enterprise", "GeoIP2-Enterprise-Test", geoip2::Enterprise);
    write_cases!("isp", "GeoIP2-ISP-Test", geoip2::Isp);
    write_cases!(
        "connection_type",
        "GeoIP2-Connection-Type-Test",
        geoip2::ConnectionType
    );
    write_cases!(
        "anonymous_ip",
        "GeoIP2-Anonymous-IP-Test",
        geoip2::AnonymousIp
    );
    write_cases!(
        "density_income",
        "GeoIP2-DensityIncome-Test",
        geoip2::DensityIncome
    );
    write_cases!("domain", "GeoIP2-Domain-Test", geoip2::Domain);
    write_cases!("asn", "GeoLite2-ASN-Test", geoip2::Asn);
    Ok(())
}

/// The first address of each network in a source file, and two addresses that
/// most databases have no record for.
fn addresses(source: &Path) -> Result<BTreeSet<IpAddr>> {
    let entries: Vec<serde_json::Map<String, serde_json::Value>> =
        serde_json::from_str(&fs::read_to_string(source)?)?;
    let mut out = BTreeSet::from(["127.0.0.1".parse()?, "2c0f:ff00::1".parse()?]);
    for network in entries.iter().flat_map(|entry| entry.keys()) {
        let address = network.split('/').next().unwrap_or(network);
        out.insert(address.parse()?);
    }
    Ok(out)
}
