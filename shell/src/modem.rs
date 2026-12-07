//! Chiamate e SMS tramite ModemManager (mmcli). Tutto passa da qui, così
//! quando il modem dei Lumia funzionerà in mainline la shell è già pronta.

use std::collections::HashMap;
use std::process::Command;

fn mmcli(args: &[&str]) -> Option<String> {
    let out = Command::new("mmcli").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Decode GLib g_strescape C-style octal bytes (\NNN) and escapes from `mmcli -K`.
pub fn unescape_mmcli(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_string();
    }
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'\\' && i + 1 < b.len() {
            if i + 3 < b.len()
                && (b'0'..=b'7').contains(&b[i + 1])
                && (b'0'..=b'7').contains(&b[i + 2])
                && (b'0'..=b'7').contains(&b[i + 3])
            {
                let val = ((b[i + 1] - b'0') as u16) * 64
                    + ((b[i + 2] - b'0') as u16) * 8
                    + ((b[i + 3] - b'0') as u16);
                if val <= 255 {
                    out.push(val as u8);
                    i += 4;
                    continue;
                }
            }
            match b[i + 1] {
                b'n' => out.push(b'\n'),
                b'r' => out.push(b'\r'),
                b't' => out.push(b'\t'),
                b'b' => out.push(0x08),
                b'f' => out.push(0x0c),
                b'v' => out.push(0x0b),
                b'\\' => out.push(b'\\'),
                b'"' => out.push(b'"'),
                other => {
                    out.push(b'\\');
                    out.push(other);
                }
            }
            i += 2;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Output "chiave : valore" di mmcli -K
pub fn parse_kv(s: &str) -> HashMap<String, String> {
    s.lines()
        .filter_map(|l| {
            let (k, v) = l.split_once(" : ")?;
            Some((k.trim().to_string(), unescape_mmcli(v.trim())))
        })
        .collect()
}

/// Percorsi D-Bus in un elenco di mmcli (Call, SMS, Modem)
pub fn parse_paths(s: &str, kind: &str) -> Vec<String> {
    let needle = format!("/org/freedesktop/ModemManager1/{kind}/");
    s.split_whitespace().filter(|w| w.starts_with(&needle)).map(|w| w.to_string()).collect()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    pub present: bool,
    pub operator: String,
    pub signal: i32,
    pub state: String,
    pub tech: String,
    /// what the SIM asks before it works: "sim-pin", "sim-puk" or "" (none)
    pub lock: String,
    /// tries left for that code (-1 unknown)
    pub retries: i32,
    /// D-Bus path of the SIM
    pub sim: String,
}

pub fn status() -> Status {
    let Some(list) = mmcli(&["-L"]) else { return Status::default() };
    if parse_paths(&list, "Modem").is_empty() {
        return Status::default();
    }
    let kv = mmcli(&["-m", "any", "-K"]).map(|s| parse_kv(&s)).unwrap_or_default();
    status_from(&kv)
}

pub fn status_from(kv: &HashMap<String, String>) -> Status {
    let get = |k: &str| kv.get(k).cloned().filter(|v| v != "--").unwrap_or_default();
    Status {
        present: true,
        operator: get("modem.3gpp.operator-name"),
        signal: get("modem.generic.signal-quality.value").parse().unwrap_or(0),
        state: get("modem.generic.state"),
        tech: get("modem.generic.access-technologies.value[1]"),
        lock: {
            let l = get("modem.generic.unlock-required");
            if l == "none" { String::new() } else { l }
        },
        retries: (1..=6)
            .filter_map(|i| kv.get(&format!("modem.generic.unlock-retries.value[{i}]")))
            .find_map(|v| {
                let l = get("modem.generic.unlock-required");
                let (name, n) = v.split_once(" (")?;
                (name.trim() == l).then(|| n.trim_end_matches(')').parse().ok()).flatten()
            })
            .unwrap_or(-1),
        sim: get("modem.generic.sim"),
    }
}

/// The SIM PIN: true when the SIM accepted it
pub fn unlock_pin(sim: &str, pin: &str) -> bool {
    if sim.is_empty() || pin.is_empty() || !pin.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    mmcli(&["-i", sim, &format!("--pin={pin}")]).is_some()
}

/// The PUK (after three wrong PINs) and a new PIN
pub fn unlock_puk(sim: &str, puk: &str, new_pin: &str) -> bool {
    if sim.is_empty() || !puk.chars().all(|c| c.is_ascii_digit()) || !new_pin.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    mmcli(&["-i", sim, &format!("--puk={puk}"), &format!("--pin={new_pin}")]).is_some()
}

/// GPS through the modem (QMI location): on or off
pub fn set_location(on: bool) -> bool {
    if on {
        mmcli(&["-m", "any", "--location-enable-gps-nmea", "--location-enable-gps-raw"]).is_some()
    } else {
        mmcli(&["-m", "any", "--location-disable-gps-nmea", "--location-disable-gps-raw"]).is_some()
    }
}

/// The last fix, if the GPS has one: (latitude, longitude)
pub fn location() -> Option<(f64, f64)> {
    let kv = parse_kv(&mmcli(&["-m", "any", "--location-get", "-K"])?);
    let lat: f64 = kv.get("modem.location.gps.latitude")?.parse().ok()?;
    let lon: f64 = kv.get("modem.location.gps.longitude")?.parse().ok()?;
    Some((lat, lon))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub path: String,
    pub number: String,
    pub incoming: bool,
    pub state: String,
}

pub fn call_from(path: &str, kv: &HashMap<String, String>) -> Call {
    let get = |k: &str| kv.get(k).cloned().unwrap_or_default();
    Call {
        path: path.to_string(),
        number: get("call.properties.number"),
        incoming: get("call.properties.direction") == "incoming",
        state: get("call.properties.state"),
    }
}

pub fn calls() -> Vec<Call> {
    let Some(list) = mmcli(&["-m", "any", "--voice-list-calls"]) else { return vec![] };
    parse_paths(&list, "Call")
        .into_iter()
        .filter_map(|p| mmcli(&["-o", &p, "-K"]).map(|s| call_from(&p, &parse_kv(&s))))
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub struct UssdReply {
    pub text: String,
    pub interactive: bool,
}

fn extract_inline_reply(stdout: &str) -> String {
    let Some(idx) = stdout.find("new reply from network:") else { return String::new() };
    let rest = stdout[idx + "new reply from network:".len()..].trim();
    if let Some(stripped) = rest.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')) {
        stripped.trim().to_string()
    } else {
        rest.trim_matches('\'').trim().to_string()
    }
}

/// Parses `mmcli -m any --3gpp-ussd-status` including multi-line indented fields
fn read_ussd_status() -> UssdReply {
    let Ok(st) = Command::new("mmcli").args(["-m", "any", "--3gpp-ussd-status"]).output() else {
        return UssdReply { text: String::new(), interactive: false };
    };
    let txt = String::from_utf8_lossy(&st.stdout);
    let mut interactive = false;
    let mut req: Vec<String> = Vec::new();
    let mut notif: Vec<String> = Vec::new();
    enum Field { None, Req, Notif }
    let mut cur = Field::None;

    for line in txt.lines() {
        let Some((_, rhs)) = line.split_once('|') else {
            cur = Field::None;
            continue;
        };
        let trimmed = rhs.trim();
        if let Some(val) = trimmed.strip_prefix("status:") {
            cur = Field::None;
            if val.trim() == "user-response" {
                interactive = true;
            }
        } else if let Some(val) = trimmed.strip_prefix("network request:") {
            let v = val.trim();
            cur = Field::Req;
            if !v.is_empty() && v != "--" {
                req.push(v.to_string());
                interactive = true;
            }
        } else if let Some(val) = trimmed.strip_prefix("network notification:") {
            let v = val.trim();
            cur = Field::Notif;
            if !v.is_empty() && v != "--" {
                notif.push(v.to_string());
            }
        } else if rhs.starts_with("  ") && !trimmed.is_empty() && !trimmed.contains(" : ") {
            match cur {
                Field::Req => req.push(trimmed.to_string()),
                Field::Notif => notif.push(trimmed.to_string()),
                Field::None => {}
            }
        } else {
            cur = Field::None;
        }
    }

    let text = if !req.is_empty() {
        req.join("\n")
    } else {
        notif.join("\n")
    };
    UssdReply { text, interactive }
}

/// Initiates an interactive USSD session (e.g. *121#, *152#)
pub fn ussd_initiate(code: &str) -> Result<UssdReply, String> {
    let clean: String = code.chars().filter(|c| c.is_ascii_digit() || *c == '*' || *c == '#').collect();
    if !clean.starts_with('*') || !clean.ends_with('#') || clean.len() < 3 {
        return Err("Invalid USSD code".into());
    }
    // Clear any leftover session before starting a fresh one
    let _ = Command::new("mmcli").args(["-m", "any", "--3gpp-ussd-cancel"]).output();
    let arg = format!("--3gpp-ussd-initiate={clean}");
    let out = Command::new("mmcli").args(["-m", "any", &arg]).output().map_err(|_| "ModemManager not available".to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let inline = extract_inline_reply(&stdout);
    let st = read_ussd_status();
    let text = if !inline.is_empty() { inline } else { st.text };
    if !text.is_empty() || out.status.success() {
        return Ok(UssdReply { text, interactive: st.interactive });
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if err.is_empty() { "USSD request failed".into() } else { err })
}

/// Sends a reply (e.g. "1", "2") inside an active USSD menu session
pub fn ussd_respond(answer: &str) -> Result<UssdReply, String> {
    let clean: String = answer.trim().chars().filter(|c| !c.is_control()).collect();
    if clean.is_empty() {
        return Err("Empty reply".into());
    }
    let prev = read_ussd_status();
    let arg = format!("--3gpp-ussd-respond={clean}");
    let out = Command::new("mmcli").args(["-m", "any", &arg]).output().map_err(|_| "ModemManager not available".to_string())?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { "USSD reply failed".into() } else { err });
    }
    let inline = extract_inline_reply(&stdout);
    if !inline.is_empty() {
        let st = read_ussd_status();
        return Ok(UssdReply { text: inline, interactive: st.interactive });
    }
    // Many QMI/3GPP modems return '' on Respond and populate network request/notification 0.5-3s later
    for i in 0..24 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        let st = read_ussd_status();
        if !st.text.is_empty() && st.text != prev.text {
            return Ok(st);
        }
        if !st.interactive && i >= 10 {
            if !st.text.is_empty() && st.text != prev.text {
                return Ok(st);
            }
            return Ok(UssdReply { text: "Session finished (no additional message).".into(), interactive: false });
        }
    }
    let st = read_ussd_status();
    if !st.text.is_empty() {
        Ok(st)
    } else {
        Ok(UssdReply { text: "Session finished (no additional message).".into(), interactive: false })
    }
}

pub fn ussd_cancel() {
    let _ = Command::new("mmcli").args(["-m", "any", "--3gpp-ussd-cancel"]).output();
}

/// Avvia una chiamata, restituisce il percorso D-Bus
pub fn dial(number: &str) -> Option<String> {
    let clean: String = number.chars().filter(|c| c.is_ascii_digit() || *c == '+' || *c == '*' || *c == '#').collect();
    if clean.is_empty() {
        return None;
    }
    let out = mmcli(&["-m", "any", &format!("--voice-create-call=number={clean}")])?;
    let path = parse_paths(&out, "Call").into_iter().next()?;
    mmcli(&["-o", &path, "--start"])?;
    Some(path)
}

pub fn accept(path: &str) -> bool {
    mmcli(&["-o", path, "--accept"]).is_some()
}

/// A keypad tone during the call (IVR menus)
pub fn dtmf(path: &str, tone: &str) -> bool {
    mmcli(&["-o", path, &format!("--send-dtmf={tone}")]).is_some()
}

/// Puts the active call on hold, or brings the held one back
/// (ModemManager: hold the active calls, take the held or waiting one)
pub fn hold_swap() {
    let _ = mmcli(&["-m", "any", "--voice-hold-and-accept"]);
}

/// Microphone off during a call
pub fn set_mic_mute(on: bool) {
    crate::voice::mute(on);
}

/// Loudspeaker or earpiece during a call
pub fn set_speaker(on: bool) {
    crate::voice::route(on);
}

pub fn hangup(path: &str) -> bool {
    mmcli(&["-o", path, "--hangup"]).is_some()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Sms {
    pub path: String,
    pub number: String,
    pub text: String,
    /// RFC 3339 dal modem
    pub timestamp: String,
    pub outgoing: bool,
}

pub fn sms_from(path: &str, kv: &HashMap<String, String>) -> Sms {
    let get = |k: &str| kv.get(k).cloned().unwrap_or_default();
    Sms {
        path: path.to_string(),
        number: get("sms.content.number"),
        text: get("sms.content.text"),
        timestamp: get("sms.properties.timestamp"),
        outgoing: get("sms.properties.pdu-type") == "submit",
    }
}

/// SMS ricevuti completi presenti nel modem
pub fn received_sms() -> Vec<Sms> {
    let Some(list) = mmcli(&["-m", "any", "--messaging-list-sms"]) else { return vec![] };
    parse_paths(&list, "SMS")
        .into_iter()
        .filter_map(|p| {
            let kv = parse_kv(&mmcli(&["-s", &p, "-K"])?);
            (kv.get("sms.properties.state").map(String::as_str) == Some("received")).then(|| sms_from(&p, &kv))
        })
        .collect()
}

pub fn delete_sms(path: &str) {
    mmcli(&["-m", "any", &format!("--messaging-delete-sms={path}")]);
}

/// mmcli separa i campi con la virgola e usa gli apici per i valori:
/// gli apici nel testo diventano apostrofi tipografici
pub fn sms_create_arg(number: &str, text: &str) -> String {
    let text = text.replace('\'', "\u{2019}");
    let number: String = number.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    format!("--messaging-create-sms=text='{text}',number='{number}'")
}

pub fn send_sms(number: &str, text: &str) -> bool {
    let Some(out) = mmcli(&["-m", "any", &sms_create_arg(number, text)]) else { return false };
    let Some(path) = parse_paths(&out, "SMS").into_iter().next() else { return false };
    mmcli(&["-s", &path, "--send"]).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEM: &str = "modem.generic.state                          : registered
modem.generic.signal-quality.value           : 67
modem.generic.access-technologies.value[1]   : lte
modem.3gpp.operator-name                     : TIM";

    #[test]
    fn modem_status() {
        let s = status_from(&parse_kv(MODEM));
        assert_eq!(s.operator, "TIM");
        assert_eq!(s.signal, 67);
        assert_eq!(s.state, "registered");
        assert_eq!(s.tech, "lte");
    }

    #[test]
    fn call_and_paths() {
        let list = "    /org/freedesktop/ModemManager1/Call/3 incoming (ringing-in)\n";
        assert_eq!(parse_paths(list, "Call"), vec!["/org/freedesktop/ModemManager1/Call/3"]);
        let kv = parse_kv("call.properties.number    : +393331234567\ncall.properties.direction : incoming\ncall.properties.state     : ringing-in");
        let c = call_from("/x", &kv);
        assert!(c.incoming);
        assert_eq!(c.state, "ringing-in");
        assert_eq!(c.number, "+393331234567");
    }

    #[test]
    fn sms_parse_and_escape() {
        let kv = parse_kv("sms.content.number : +39333\nsms.content.text : Ci vediamo alle 8 : ok\nsms.properties.pdu-type : deliver\nsms.properties.timestamp : 2026-11-25T22:47:00+01:00");
        let s = sms_from("/s", &kv);
        assert_eq!(s.text, "Ci vediamo alle 8 : ok");
        assert!(!s.outgoing);
        assert_eq!(sms_create_arg("+39 333-1", "l'ora"), "--messaging-create-sms=text='l\u{2019}ora',number='+393331'");
    }
}

/// Mobile data: NetworkManager needs a mobile connection with the operator's
/// APN. Made once, from the operator code of the SIM and the public list of
/// APNs (mobile-broadband-provider-info): nothing to type for the owner
pub fn ensure_data_connection() -> bool {
    let have = Command::new("nmcli")
        .args(["-t", "-f", "TYPE", "connection", "show"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.trim() == "gsm"))
        .unwrap_or(false);
    if have {
        return true;
    }
    let kv = mmcli(&["-m", "any", "-K"]).map(|s| parse_kv(&s)).unwrap_or_default();
    let code = kv.get("modem.3gpp.operator-code").cloned().unwrap_or_default();
    let apn = apn_for(&code).unwrap_or_default();
    let mut args = vec!["connection", "add", "type", "gsm", "ifname", "*", "con-name", "Mobile data", "connection.autoconnect", "yes"];
    if !apn.is_empty() {
        args.push("apn");
        args.push(&apn);
    }
    Command::new("nmcli").args(&args).output().map(|o| o.status.success()).unwrap_or(false)
}

/// The internet APN of an operator (MCC+MNC, "22201") from
/// serviceproviders.xml; the first one marked for internet, or the first one
pub fn apn_for(code: &str) -> Option<String> {
    if code.len() < 5 {
        return None;
    }
    let (mcc, mnc) = code.split_at(3);
    let xml = std::fs::read_to_string("/usr/share/mobile-broadband-provider-info/serviceproviders.xml").ok()?;
    apn_in(&xml, mcc, mnc)
}

pub fn apn_in(xml: &str, mcc: &str, mnc: &str) -> Option<String> {
    let mnc_alt = mnc.trim_start_matches('0');
    for prov in xml.split("<provider").skip(1) {
        let prov = prov.split("</provider>").next().unwrap_or("");
        let gsm = prov.split("<gsm>").nth(1)?.split("</gsm>").next().unwrap_or("");
        let matches = gsm.split("<network-id").skip(1).any(|n| {
            let get = |k: &str| n.split(&format!("{k}=\"")).nth(1).and_then(|v| v.split('"').next()).unwrap_or("");
            get("mcc") == mcc && (get("mnc") == mnc || get("mnc").trim_start_matches('0') == mnc_alt)
        });
        if !matches {
            continue;
        }
        let apns: Vec<&str> = gsm.split("<apn ").skip(1).collect();
        let pick = apns.iter().find(|a| a.contains("<usage type=\"internet\"")).or(apns.first())?;
        return pick.split("value=\"").nth(1).and_then(|v| v.split('"').next()).map(|v| v.to_string());
    }
    None
}

#[cfg(test)]
mod apn_tests {
    #[test]
    fn finds_internet_apn() {
        let xml = r#"<serviceproviders><country code="it"><provider><name>TIM</name><gsm>
            <network-id mcc="222" mnc="01"/>
            <apn value="wap.tim.it"><usage type="wap"/></apn>
            <apn value="ibox.tim.it"><usage type="internet"/></apn></gsm></provider>
            <provider><name>Iliad</name><gsm><network-id mcc="222" mnc="50"/><apn value="iliad"><usage type="internet"/></apn></gsm></provider>
            </country></serviceproviders>"#;
        assert_eq!(super::apn_in(xml, "222", "01").as_deref(), Some("ibox.tim.it"));
        assert_eq!(super::apn_in(xml, "222", "50").as_deref(), Some("iliad"));
        assert_eq!(super::apn_in(xml, "222", "99"), None);
    }

    #[test]
    fn parse_kv_decodes_bengali_octal_and_escapes() {
        let raw = "sms.content.number : Teletalk\nsms.content.text   : Unlimited_Data \\340\\246\\205\\340\\246\\254\\nLine2\\\\end\n";
        let kv = super::parse_kv(raw);
        assert_eq!(kv.get("sms.content.number").map(String::as_str), Some("Teletalk"));
        assert_eq!(kv.get("sms.content.text").map(String::as_str), Some("Unlimited_Data অব\nLine2\\end"));
    }
}
