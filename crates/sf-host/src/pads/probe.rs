//! The pad probe behind `sf-game pads`: what the environment tells the pad
//! backend, each pad `gilrs` sees, and every event it reports, live. It is
//! for a pad that is seen but never claims a side (a Steam Deck under
//! Steam): it shows whether events arrive at all, and if they do, which
//! native codes they carry and what `gilrs` mapped them to.

use std::io::Write;
use std::time::{Duration, Instant};

use gilrs::{EventType, Gamepad, GilrsBuilder};

/// The variable Steam fills with SDL mappings, which `gilrs` reads by default.
pub const CONFIG_VAR: &str = "SDL_GAMECONTROLLERCONFIG";
/// The variable Steam fills with the devices SDL games should not open.
pub const IGNORE_VAR: &str = "SDL_GAMECONTROLLER_IGNORE_DEVICES";

/// The lines of an SDL mapping list that name a Valve device: vendor id
/// 28de in the GUID (byte-swapped there as `de28`) or "Steam" in the name.
pub fn steam_lines(config: &str) -> Vec<&str> {
    config
        .lines()
        .map(str::trim)
        .filter(|line| {
            let lower = line.to_ascii_lowercase();
            lower.contains("28de") || lower.contains("de28") || lower.contains("steam")
        })
        .collect()
}

/// The report on the two variables, one line each, then the Valve lines.
pub fn env_report(config: Option<&str>, ignore: Option<&str>) -> Vec<String> {
    let mut lines = Vec::new();
    match config {
        None => lines.push(format!("{CONFIG_VAR}: not set")),
        Some(config) => {
            let valve = steam_lines(config);
            lines.push(format!(
                "{CONFIG_VAR}: set, {} bytes, {} lines, {} naming 28de or Steam",
                config.len(),
                config.lines().count(),
                valve.len()
            ));
            lines.extend(valve.into_iter().map(|line| format!("  {line}")));
        }
    }
    lines.push(match ignore {
        None => format!("{IGNORE_VAR}: not set"),
        Some(ignore) => format!("{IGNORE_VAR}: {ignore}"),
    });
    lines
}

/// A pad's ids and mapping, as the log and the probe write them:
/// `28de:11ff, mapping SdlMappings`.
pub fn ids_and_mapping(pad: &Gamepad<'_>) -> String {
    let hex = |id: Option<u16>| id.map_or("????".to_owned(), |id| format!("{id:04x}"));
    format!("{}:{}, mapping {:?}", hex(pad.vendor_id()), hex(pad.product_id()), pad.mapping_source())
}

fn describe(pad: &Gamepad<'_>) -> String {
    let uuid: String = pad.uuid().iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "pad {}: \"{}\" (os name \"{}\", map name {:?}), {}, uuid {uuid}, power {:?}, {}",
        usize::from(pad.id()),
        pad.name(),
        pad.os_name(),
        pad.map_name(),
        ids_and_mapping(pad),
        pad.power_info(),
        if pad.is_connected() { "connected" } else { "not connected" }
    )
}

fn event_line(event: &EventType) -> String {
    match event {
        EventType::ButtonPressed(b, code) => format!("ButtonPressed  {b:?} code {code}"),
        EventType::ButtonRepeated(b, code) => format!("ButtonRepeated {b:?} code {code}"),
        EventType::ButtonReleased(b, code) => format!("ButtonReleased {b:?} code {code}"),
        EventType::ButtonChanged(b, v, code) => format!("ButtonChanged  {b:?} code {code} value {v:.3}"),
        EventType::AxisChanged(a, v, code) => format!("AxisChanged    {a:?} code {code} value {v:.3}"),
        other => format!("{other:?}"),
    }
}

/// Run the probe for `seconds`, printing to stdout. With `env_mappings`
/// false, `gilrs` ignores `SDL_GAMECONTROLLERCONFIG`. The default filters
/// (deadzone, d-pad axes to buttons, repeats) are off, so every event the
/// backend reads is printed. Returns the exit code.
pub fn run(seconds: u64, env_mappings: bool) -> i32 {
    let mut out = std::io::stdout();
    let mut say = |line: &str| {
        let _ = writeln!(out, "{line}");
        let _ = out.flush();
    };
    say(&format!("{} pad probe", sf_engine::version::full_banner()));
    for line in env_report(
        std::env::var(CONFIG_VAR).ok().as_deref(),
        std::env::var(IGNORE_VAR).ok().as_deref(),
    ) {
        say(&line);
    }
    say(&format!(
        "gilrs: env mappings {}, default filters off",
        if env_mappings { "on" } else { "off (--no-env-mappings)" }
    ));
    let mut gilrs = match GilrsBuilder::new().add_env_mappings(env_mappings).with_default_filters(false).build() {
        Ok(gilrs) => gilrs,
        Err(e) => {
            say(&format!("the pad backend did not start: {e}"));
            return 1;
        }
    };
    let start = Instant::now();
    // The backend reports pads already plugged in a moment after it starts.
    let mut early = Vec::new();
    while start.elapsed() < super::SETTLE {
        while let Some(ev) = gilrs.next_event() {
            early.push(ev);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let pads: Vec<String> = gilrs.gamepads().map(|(_, pad)| describe(&pad)).collect();
    if pads.is_empty() {
        say("no gamepads seen");
    }
    for pad in pads {
        say(&pad);
    }
    say(&format!(
        "press each button, move the d-pad and both sticks ({seconds} s, Ctrl+C to stop)"
    ));
    let stamp = |at: Instant| format!("{:8.3}", at.duration_since(start).as_secs_f64());
    for ev in early {
        say(&format!("{} pad {} {}", stamp(start), usize::from(ev.id), event_line(&ev.event)));
    }
    let deadline = start + Duration::from_secs(seconds);
    let mut count = 0usize;
    while Instant::now() < deadline {
        while let Some(ev) = gilrs.next_event() {
            count += 1;
            let mut line = format!("{} pad {} {}", stamp(Instant::now()), usize::from(ev.id), event_line(&ev.event));
            if ev.event == EventType::Connected {
                line = format!("{line}: {}", describe(&gilrs.gamepad(ev.id)));
            }
            say(&line);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    say(&format!("done: {count} events"));
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "030000005e0400008e02000010010000,Xbox 360 Controller,a:b0,b:b1,platform:Linux,\n\
        03000000de280000ff11000001000000,Steam Virtual Gamepad,a:b0,b:b1,platform:Linux,\n\
        0300ab12de280000ff11000001000000,Steam Deck,a:b0,platform:Linux,\n";

    #[test]
    fn steam_lines_keep_valve_guids_and_steam_names() {
        let lines = steam_lines(CONFIG);
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("Steam Virtual Gamepad"));
        assert!(lines[1].starts_with("0300ab12de28"));
        assert!(steam_lines("").is_empty());
    }

    #[test]
    fn env_report_says_what_is_set() {
        assert_eq!(
            env_report(None, None),
            vec![format!("{CONFIG_VAR}: not set"), format!("{IGNORE_VAR}: not set")]
        );
        let report = env_report(Some(CONFIG), Some("0x28de/0x1205"));
        assert_eq!(report[0], format!("{CONFIG_VAR}: set, {} bytes, 3 lines, 2 naming 28de or Steam", CONFIG.len()));
        assert!(report[1].starts_with("  03000000de28"));
        assert_eq!(report[3], format!("{IGNORE_VAR}: 0x28de/0x1205"));
    }
}
