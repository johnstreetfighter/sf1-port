//! Every fighter's throw on the lifted engine is the translation's, data
//! against data (ADR-0059): the bank the translation builds, read by the
//! lifted engine's loader, gives each of the twelve the same throw as the
//! lifted engine's own builder. Ryu and Ken are held both drawn by the art
//! and from the ROM's poses alone.

use lifted_engine::fighter_data::{build_player, with_throw_at, Book, Entry, FighterData, Header, StreamName, TournamentFighter as Lifted};
use sf_engine::data_bank::DataBank;
use sf_sameness::{drawing, translation_fighter, translation_slot};

/// A throw, with no places in it: its two headers, the frames it draws
/// turned away, and the entries of the two streams they start.
type View = (Header, Header, u64, Vec<Entry>, Vec<Entry>);

fn view(data: &FighterData) -> View {
    let throws = data.throws.expect("he has a throw");
    let stream = |header: Header, name: StreamName| {
        let place = header.stream.expect("its stream");
        let stream = &data.streams[usize::from(place.stream)];
        assert_eq!(stream.name, name);
        stream.entries.clone()
    };
    let bare = |header: Header| Header { stream: None, ..header };
    (
        bare(throws.throw),
        bare(throws.thrown),
        throws.back_turned,
        stream(throws.throw, StreamName::Throw),
        stream(throws.thrown, StreamName::Thrown),
    )
}

/// `fighter`'s throw as the translation's bank built it, read by the
/// lifted engine's loader.
fn translation_s(rom: &[u8], bank: &DataBank, fighter: Lifted) -> View {
    let entry = bank.throw_entry(translation_fighter(fighter)).unwrap_or_else(|| panic!("the translation gives {fighter:?} a throw"));
    let (image, _) = translation_slot(rom, bank, fighter);
    let data = with_throw_at(&image, fighter, entry.throw_header, entry.thrown_header, entry.back_turned_poses)
        .unwrap_or_else(|| panic!("{fighter:?}'s throw, as the translation wrote it, loads"));
    view(&data)
}

#[test]
fn every_fighter_s_throw_drawn_by_the_art_is_the_translation_s() {
    let Some(rom) = sf_sameness::rom() else { return };
    let Some(art) = sf_sameness::art() else { return };
    let bank = DataBank::build(&rom, &art.catalogues);
    let shotos: Vec<_> = [Lifted::Ryu, Lifted::Ken].into_iter().map(|f| (f, drawing(&art, f))).collect();
    let drawn: Vec<_> = shotos.iter().map(|(f, (poses, moves))| (*f, poses, moves)).collect();
    let book = Book::from_rom_with_art(&rom, &drawn);
    for fighter in Lifted::ALL {
        let lifted = match fighter {
            Lifted::Ryu | Lifted::Ken => view(book.fighter(fighter).expect("loaded")),
            _ => {
                let (poses, moves) = drawing(&art, fighter);
                view(&build_player(&rom, fighter, &poses, &moves).unwrap_or_else(|why| panic!("{fighter:?}: {why}")))
            }
        };
        assert_eq!(lifted, translation_s(&rom, &bank, fighter), "{fighter:?}");
    }
}

#[test]
fn ryu_s_and_ken_s_throws_from_the_rom_alone_are_the_translation_s() {
    let Some(rom) = sf_sameness::rom() else { return };
    let bank = DataBank::build(&rom, &[]);
    let book = Book::from_rom(&rom);
    for fighter in [Lifted::Ryu, Lifted::Ken] {
        assert_eq!(view(book.fighter(fighter).expect("loaded")), translation_s(&rom, &bank, fighter), "{fighter:?}");
    }
}

/// A negative control: Retsu's being thrown with its first pose in the
/// air held a frame less than the art's is not the translation's.
#[test]
fn a_changed_throw_is_not_the_translation_s() {
    let Some(rom) = sf_sameness::rom() else { return };
    let Some(art) = sf_sameness::art() else { return };
    let bank = DataBank::build(&rom, &art.catalogues);
    let (poses, mut moves) = drawing(&art, Lifted::Retsu);
    moves.thrown[1].1 -= 1;
    let lifted = view(&build_player(&rom, Lifted::Retsu, &poses, &moves).expect("Retsu builds"));
    assert_ne!(lifted, translation_s(&rom, &bank, Lifted::Retsu));
}
