//! A fighter's moves' frames along their paths, as the export's table walk
//! read them.

use crate::difference::{Difference, Field, Named};
use crate::export::Export;
use lifted_engine::fighter_data::{Body, Entry, FighterData, Header, Place, StreamRoutine, TournamentFighter};
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// A frame as the export writes it: its ticks, its push box as the ROM
/// orders it, its two hurt boxes and its live attack box as
/// `[dx, dy, hw, hh]`, and whether it is invulnerable.
fn exported(ticks: u32, body: &Body, flags: u8) -> Value {
    let rect = |b: [i8; 4]| json!([b[2], b[0], b[3] as u8, b[1] as u8]);
    let mut frame = json!({
        "ticks": ticks,
        "push": body.reach,
        "tight": rect(body.inner),
        "loose": rect(body.outer),
    });
    if flags & 0x80 != 0 {
        frame["attack"] = rect(body.attack);
    }
    if flags & 0x08 != 0 {
        frame["invulnerable"] = json!(true);
    }
    frame
}

/// A move's frames along its stream's primary path, as the export's table
/// walk takes them: the header's first, the stream's jumps followed until
/// one goes back to a frame passed, a spin's turns made, and a frame that
/// shows the boxes of the one before merged with it. And how the path ends.
fn primary_path(data: &FighterData, header: &Header) -> (Vec<Value>, &'static str) {
    let ticks = |repeats: u8, hold: u8| (u32::from(repeats) + 1) * (u32::from(hold) + 1);
    let mut frames = vec![exported(ticks(header.repeats, header.hold), &header.body, header.flags)];
    let mut end = "end";
    if let Some(mut at) = header.stream {
        let (mut visited, mut spin) = (BTreeSet::new(), (0u8, at));
        let mut steps = 0;
        end = loop {
            // The export's walk stops here, as no stream comes near it.
            steps += 1;
            if steps > 400 {
                break "cap";
            }
            let next = Place { entry: at.entry + 1, ..at };
            match *data.entry(at) {
                Entry::End => break "end",
                Entry::GoTo(target) if visited.contains(&target) => break "loop",
                Entry::GoTo(target) => at = target,
                Entry::Call { routine: StreamRoutine::CpuFollowUp, .. } => break "CPU follow-up",
                Entry::Call { routine: StreamRoutine::RyuSpin | StreamRoutine::KenSpin, parameter } => {
                    spin = (parameter, next);
                    at = next;
                }
                Entry::Call { routine: StreamRoutine::RyuSpinAgain | StreamRoutine::KenSpinAgain, .. } if spin.0 != 0 => {
                    spin.0 -= 1;
                    at = spin.1;
                }
                // A call the stream does not go on past chooses in code.
                Entry::Call { .. } if usize::from(next.entry) >= data.streams[usize::from(at.stream)].entries.len() => {
                    break "routine"
                }
                Entry::Call { .. } | Entry::Own(_) => at = next,
                Entry::Frame(frame) => {
                    visited.insert(at);
                    frames.push(exported(frame.ticks(), &frame.body, frame.flags));
                    at = next;
                }
            }
        };
    }
    (merge(frames), end)
}

/// Frames that show the boxes of the one before merged with it.
pub(crate) fn merge(frames: Vec<Value>) -> Vec<Value> {
    let mut merged: Vec<Value> = Vec::new();
    for frame in frames {
        let shape = |f: &Value| {
            let mut f = f.clone();
            f.as_object_mut().expect("a frame").remove("ticks");
            f
        };
        match merged.last_mut() {
            Some(last) if shape(last) == shape(&frame) => {
                let sum = last["ticks"].as_u64().expect("ticks") + frame["ticks"].as_u64().expect("ticks");
                last["ticks"] = json!(sum);
            }
            _ => merged.push(frame),
        }
    }
    merged
}

/// Where two runs of frames part: the frame, from 1, and what each side has
/// there, by the frame's field (`tight`, `ticks`), or how many frames
/// each has.
fn parting(ours: &[Value], theirs: &[Value]) -> (usize, String, String) {
    for (i, (a, b)) in ours.iter().zip(theirs).enumerate() {
        if a != b {
            let keys: BTreeSet<&String> = a.as_object().into_iter().chain(b.as_object()).flat_map(|o| o.keys()).collect();
            let key = keys.into_iter().find(|k| a.get(k.as_str()) != b.get(k.as_str())).cloned().unwrap_or_default();
            let show = |v: &Value| format!("{key} {}", v.get(key.as_str()).map_or("none".to_owned(), Value::to_string));
            return (i + 1, show(a), show(b));
        }
    }
    let n = ours.len().min(theirs.len()) + 1;
    (n, format!("{} frames", ours.len()), format!("{} frames", theirs.len()))
}

/// A table move the export found played has a `same_as_played`. It names
/// a play by the play's name in the export: `LP s1`, or `LP s1 (3)`
/// where different plays took the name first. The play is the style's
/// first of that move's name and strength, whichever of them showed the
/// frames. Whether one of the style's plays of that name and strength
/// shows the table's frames: the same boxes and ticks, the last shown a
/// tick longer.
fn as_played(export: &Export, exported_style: &Value, played: &str, ours: &[Value]) -> bool {
    let shown = |run: &str| {
        let Some(theirs) = export.frames(run).as_array() else { return false };
        let mut theirs = theirs.clone();
        for frame in &mut theirs {
            let frame = frame.as_object_mut().expect("a frame");
            frame.remove("cancel");
            frame.remove("projectiles");
        }
        let mut theirs = merge(theirs);
        let Some(last) = theirs.last_mut() else { return false };
        last["ticks"] = json!(last["ticks"].as_u64().unwrap_or(1) - 1);
        theirs == ours
    };
    let named = export.played(played);
    export
        .plays(exported_style)
        .filter(|m| m["name"] == named["name"] && m["strength"] == named["strength"])
        .filter_map(|m| m["frames"].as_str())
        .any(shown)
}

/// The fighter's moves against the export's table in `style`: how many
/// were compared, and every difference. A move's end is compared whether
/// or not its frames differ.
pub(crate) fn compare(fighter: TournamentFighter, style: &str, data: &FighterData, export: &Export) -> (usize, Vec<Difference>) {
    let Some(exported_style) = export.style(style) else {
        panic!("{fighter:?}: the export has no style {style}");
    };
    let table = exported_style["table"].as_array().map(Vec::as_slice).unwrap_or_default();
    let named = |slot: u8, name: Option<String>| Named { fighter, style: style.to_owned(), slot, name };
    let mut differences = Vec::new();
    let mut compared = 0;
    for exported in table {
        let slot = exported["slot"].as_u64().expect("a slot") as u8;
        let this = named(slot, exported["name"].as_str().map(str::to_owned));
        let Some(header) = data.moves.get(usize::from(slot)) else {
            differences.push(this.differs(Field::NoSuchMove, None, "no such move".into(), "a move".into()));
            continue;
        };
        compared += 1;
        let (ours, end) = primary_path(data, header);
        match (exported["frames"].as_str(), exported["same_as_played"].as_str()) {
            (Some(run), _) => {
                let theirs = export.frames(run).as_array().map(Vec::as_slice).unwrap_or_default();
                if ours != theirs {
                    let (at, a, b) = parting(&ours, theirs);
                    differences.push(this.differs(Field::Frames, Some(at), a, b));
                }
            }
            (None, Some(played)) => {
                if !as_played(export, exported_style, played, &ours) {
                    differences.push(this.differs(Field::Frames, None, format!("{} frames", ours.len()), format!("as {played} played")));
                }
            }
            _ => panic!("{fighter:?} {style}: slot {slot} has no frames in the export"),
        }
        if exported["ends"] != end {
            differences.push(this.differs(Field::End, None, end.to_owned(), exported["ends"].to_string()));
        }
    }
    for slot in 0..data.moves.len() as u8 {
        if !table.iter().any(|e| e["slot"] == slot) {
            differences.push(named(slot, None).differs(Field::NotInExport, None, "a move".into(), "no such move".into()));
        }
    }
    (compared, differences)
}
