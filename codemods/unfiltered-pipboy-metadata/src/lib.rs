// SPDX-License-Identifier: GPL-3.0-or-later
use nvforever_codemod::{export_codemod_v03, forms, types::{Error, ErrorCode}};
use nvforever_codemod::v03::{mod_interop, CodeModV03};
use std::fmt::Write as _;

const CALLER: &str = "unfiltered-pipboy";
const METHOD: &str = "lookup-v1";
const MAX_IDS: usize = 32;
const MAX_PAYLOAD: usize = 8192;

fn error(code: ErrorCode, message: &str) -> Error {
    Error { code, message: message.into() }
}

fn ids(payload: &[u8]) -> Result<Vec<u32>, Error> {
    let bad = || error(ErrorCode::InvalidArg, "expected 1..32 unique nonzero decimal form IDs");
    if payload.is_empty() || payload.len() > MAX_IDS * 11 { return Err(bad()); }
    let input = std::str::from_utf8(payload).map_err(|_| bad())?;
    let mut out = Vec::new();
    for token in input.split(',') {
        if token.is_empty() || token.len() > 10 || !token.bytes().all(|b| b.is_ascii_digit()) {
            return Err(bad());
        }
        let id = token.parse::<u32>().map_err(|_| bad())?;
        if id == 0 || out.contains(&id) || out.len() >= MAX_IDS { return Err(bad()); }
        out.push(id);
    }
    Ok(out)
}

#[derive(Default)]
struct Metadata {
    name: Option<String>,
    kind: Option<String>,
    value: Option<i32>,
    weight: Option<f32>,
}

fn read_form(id: u32) -> Metadata {
    Metadata {
        name: forms::name(id),
        kind: forms::form_type(id).ok(),
        value: forms::value(id),
        weight: forms::weight(id),
    }
}

fn encode(request: &[u32], mut read: impl FnMut(u32) -> Metadata) -> Result<Vec<u8>, Error> {
    let mut out = String::from("v1\n");
    for &id in request {
        let data = read(id);
        let kind = data.kind.filter(|s| s.len() <= 4 && s.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())).unwrap_or_default();
        let value = data.value.filter(|v| *v >= 0).map(|v| v.to_string()).unwrap_or_default();
        let weight = data.weight.filter(|v| v.is_finite() && *v >= 0.0).map(|v| v.to_string()).unwrap_or_default();
        let name = data.name.unwrap_or_default();
        let mut cut = name.len().min(100);
        while !name.is_char_boundary(cut) { cut -= 1; }
        write!(&mut out, "{id}\t{kind}\t{value}\t{weight}\t").unwrap();
        for b in name.as_bytes().iter().take(cut) { write!(&mut out, "{b:02x}").unwrap(); }
        out.push('\n');
        if out.len() > MAX_PAYLOAD { return Err(error(ErrorCode::InvalidArg, "response exceeds protocol limit")); }
    }
    Ok(out.into_bytes())
}

struct Bridge;
impl CodeModV03 for Bridge {
    fn init() -> Result<(), String> {
        mod_interop::export_function(METHOD, "decimal form IDs (1-32); v1 tab rows with hex UTF-8 name").map_err(|e| e.message)
    }

    fn on_interop_call(caller: &str, method: &str, payload: &[u8]) -> Result<Vec<u8>, Error> {
        if caller != CALLER { return Err(error(ErrorCode::Denied, "Pip-Boy client only")); }
        if method != METHOD { return Err(error(ErrorCode::NotFound, "unknown method")); }
        let request = ids(payload)?;
        encode(&request, read_form)
    }
}
export_codemod_v03!(Bridge);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_ids() {
        assert_eq!(ids(b"1,4294967295").unwrap(), vec![1, u32::MAX]);
        for bad in [b"".as_slice(), b"0", b"1,1", b"1,", b"+1", b"4294967296", b"1, 2"] {
            assert!(ids(bad).is_err());
        }
        let long = (1..=33).map(|n| n.to_string()).collect::<Vec<_>>().join(",");
        assert!(ids(long.as_bytes()).is_err());
    }
    #[test]
    fn wire_fixture() {
        let response=encode(&[1,2], |id| if id == 1 { Metadata {
            name: Some("Pistol".into()), kind: Some("WEAP".into()), value: Some(20), weight: Some(2.5)
        }} else { Metadata::default() }).unwrap();
        assert_eq!(response, b"v1\n1\tWEAP\t20\t2.5\t506973746f6c\n2\t\t\t\t\n");
    }
    #[test]
    fn unknown_invalid_and_utf8() {
        let response=encode(&[1], |_| Metadata {
            name: Some("ž".repeat(51)), kind: Some("bad\t".into()), value: Some(-1), weight: Some(f32::NAN)
        }).unwrap();
        let response=String::from_utf8(response).unwrap();
        assert!(response.starts_with("v1\n1\t\t\t\t"));
        assert!(response.ends_with('\n'));
        assert!(response.len() < 8192);
    }
}
