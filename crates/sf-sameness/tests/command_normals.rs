//! Lee's and Eagle's command normals on the lifted engine are the
//! translation's, data against data (ADR-0064): the bank the translation
//! builds, read by the lifted engine's loader, gives each the same command
//! normals as the lifted engine's own builder, header and stream, entry by
//! entry. What starts each is the lifted engine's copy of the
//! translation's tests on both sides, so it is not held here: the engine's
//! own tests and the check as played hold it.

use lifted_engine::fighter_data::{
    build_player, with_command_normals_at, Damage, Entry, FighterData, Frame, Header, Place, Poses, StreamName, ThrowMoves,
    TournamentFighter as Lifted,
};
use sf_engine::data_bank::DataBank;
use sf_sameness::{drawing, translation_slot};

/// The two with command normals.
const WITH_THEM: [Lifted; 2] = [Lifted::Lee, Lifted::Eagle];

/// An entry with no places in it: a frame with its damage by value, a
/// go-to by the stream it goes to and the entry there.
#[derive(Debug, PartialEq)]
enum Seen {
    Frame(Frame, Option<Damage>),
    GoTo(StreamName, u16),
    Other(Entry),
}

/// A stream with no places in it: its name and its entries.
type Streamed = (StreamName, Vec<Seen>);

/// His command normals with no places in them.
#[derive(Debug, PartialEq)]
struct View {
    /// Each ground one's header, its damage by value, and its stream.
    ground: Vec<(Header, Option<Damage>, Option<Streamed>)>,
    /// Each air one's streams for the three jumps.
    air: Vec<[Option<Streamed>; 3]>,
}

fn view(data: &FighterData) -> View {
    let damage = |entry: Option<u16>| entry.map(|n| data.damage[usize::from(n)]);
    let stream = |place: Place| -> Streamed {
        assert_eq!(place.entry, 0, "a command normal's stream is its own");
        let stream = &data.streams[usize::from(place.stream)];
        let seen = stream.entries.iter().map(|entry| match entry {
            Entry::Frame(frame) => Seen::Frame(Frame { damage: None, ..*frame }, damage(frame.damage)),
            Entry::GoTo(to) => Seen::GoTo(data.streams[usize::from(to.stream)].name, to.entry),
            other => Seen::Other(other.clone()),
        });
        (stream.name, seen.collect())
    };
    let normals = &data.command_normals;
    let ground = normals.ground.iter().map(|normal| {
        let header = normal.header;
        (Header { stream: None, damage: None, ..header }, damage(header.damage), header.stream.map(stream))
    });
    let air = normals.air.iter().map(|normal| normal.streams.map(|s| s.map(stream)));
    View { ground: ground.collect(), air: air.collect() }
}

/// `fighter`'s command normals as the translation's bank built them, read
/// by the lifted engine's loader from his slot.
fn translation_s(rom: &[u8], bank: &DataBank, fighter: Lifted) -> View {
    let (image, slot) = translation_slot(rom, bank, fighter);
    let data = with_command_normals_at(&image, fighter, slot)
        .unwrap_or_else(|| panic!("{fighter:?}'s command normals, as the translation wrote them, load"));
    view(&data)
}

fn lifted_s(rom: &[u8], fighter: Lifted, poses: &Poses, moves: &ThrowMoves) -> View {
    view(&build_player(rom, fighter, poses, moves).unwrap_or_else(|why| panic!("{fighter:?}: {why}")))
}

/// Lee has the knee-up kick in the straight-up and back jumps and the dive
/// kick in all three; Eagle the two-stick thrust on the ground and the
/// dive thrust in all three jumps: each as the translation's.
#[test]
fn lee_s_and_eagle_s_command_normals_are_the_translation_s() {
    let Some(rom) = sf_sameness::rom() else { return };
    let Some(art) = sf_sameness::art() else { return };
    let bank = DataBank::build(&rom, &art.catalogues);
    for fighter in WITH_THEM {
        let (poses, moves) = drawing(&art, fighter);
        let lifted = lifted_s(&rom, fighter, &poses, &moves);
        let made = |streams: &[Option<Streamed>; 3]| streams.iter().map(Option::is_some).collect::<Vec<_>>();
        let shape = (lifted.ground.len(), lifted.air.iter().map(made).collect::<Vec<_>>());
        let wanted = match fighter {
            Lifted::Lee => (0, vec![vec![true, false, true], vec![true; 3]]),
            _ => (1, vec![vec![true; 3]]),
        };
        assert_eq!(shape, wanted, "{fighter:?}'s command normals");
        assert_eq!(lifted, translation_s(&rom, &bank, fighter), "{fighter:?}");
    }
}

/// A negative control: Lee's knee-up kick drawn with his dive kick's tiles
/// is not the translation's.
#[test]
fn a_changed_command_normal_is_not_the_translation_s() {
    let Some(rom) = sf_sameness::rom() else { return };
    let Some(art) = sf_sameness::art() else { return };
    let bank = DataBank::build(&rom, &art.catalogues);
    let (mut poses, moves) = drawing(&art, Lifted::Lee);
    let kick = poses.get("dive_kick").expect("his dive kick's pose").code;
    poses.get_mut("knee_up_kick").expect("his knee-up kick's pose").code = kick;
    let lifted = lifted_s(&rom, Lifted::Lee, &poses, &moves);
    assert_ne!(lifted, translation_s(&rom, &bank, Lifted::Lee));
}
