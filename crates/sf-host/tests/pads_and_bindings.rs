//! Ticket #159 (`FE9`): pads and the extended bindings, with no pad
//! attached. The pads are numbered by connection order and a pad that
//! returns takes the first empty number; the bindings file carries the
//! menu keys, each side's pad buttons and the pads' menu buttons, and an
//! older file without them takes their defaults; each side is driven by
//! its device (under `AUTO` the keyboard until a pad is pressed, then the
//! pad that claimed it, idle while that pad is lost); a pad's Options is its side's Start
//! and its Share its coin; the frame's first press is reported by name.

use minifb::Key;
use sf_engine::front::rebind::Press;
use sf_engine::front::settings::Device;
use sf_host::bindings::{BindingsTable, CLASSIC_PAD, DEFAULT_BINDINGS, DEFAULT_MENU_PAD};
use sf_engine::config::MatchConfig;
use sf_engine::front::settings::{Row, Settings, SettingsScreen};
use sf_host::input::{claim_note, driving_pads, frame_inputs_from, source, PadClaims, Source};
use sf_host::pads::{stick_past_deadzone, PadButton, PadFrame, PadState, Slots};

#[test]
fn pads_are_numbered_by_connection_order_and_a_returning_pad_takes_the_first_empty_number() {
    let mut slots = Slots::default();
    assert_eq!(slots.connect(7), Some(0), "the first pad is PAD 1");
    assert_eq!(slots.connect(7), None, "a pad already numbered keeps its number");
    assert_eq!(slots.connect(3), Some(1), "the second is PAD 2");
    assert_eq!(slots.connect(9), None, "a third pad is ignored");
    assert_eq!(slots.disconnect(7), Some(0));
    assert_eq!(slots.disconnect(7), None);
    assert_eq!(slots.seen(), [true, true], "PAD 1 was seen, and is lost");
    assert_eq!(slots.connect(9), Some(0), "the next pad seen takes PAD 1");
    assert_eq!((slots.id(0), slots.id(1)), (Some(9), Some(3)));
}

#[test]
fn every_pad_button_has_a_name_that_reads_back() {
    for b in PadButton::ALL {
        assert_eq!(PadButton::from_name(b.name()), Some(b));
    }
    assert_eq!(PadButton::from_name("cross"), Some(PadButton::Cross));
    assert_eq!(PadButton::from_name("START"), None);
}

#[test]
fn the_bindings_file_carries_the_menu_keys_and_the_pads() {
    let mut t = DEFAULT_BINDINGS;
    assert_eq!(t.menu.all(), [Key::Enter, Key::Backspace, Key::Space, Key::Q, Key::E]);
    assert_eq!(t.p1_pad, CLASSIC_PAD);
    assert_eq!(
        CLASSIC_PAD.buttons,
        [PadButton::Square, PadButton::Triangle, PadButton::R1, PadButton::Cross, PadButton::Circle, PadButton::R2]
    );
    assert_eq!(t.menu_pad, [PadButton::Cross, PadButton::Circle, PadButton::Options, PadButton::L1, PadButton::R1]);
    t.menu.confirm = Key::NumPadEnter;
    t.p2_pad.buttons[0] = PadButton::L2;
    t.menu_pad[1] = PadButton::Share;
    let text = t.to_toml();
    assert!(text.contains("[menu]\nconfirm = \"NumPadEnter\"\n"), "{text}");
    assert!(text.contains("[p2_pad]\n"), "{text}");
    assert!(text.contains("button1 = \"L2\""), "{text}");
    assert!(text.contains("[menu_pad]\nconfirm = \"CROSS\"\nback = \"SHARE\""), "{text}");
    assert_eq!(BindingsTable::from_toml(&text), Ok(t));

    // A file from before the pads: the 25 keys only. The rest are defaults.
    let old: String = DEFAULT_BINDINGS.to_toml().split("\n[menu]").next().unwrap().to_owned();
    assert_eq!(BindingsTable::from_toml(&old), Ok(DEFAULT_BINDINGS));

    // Refused: Escape on a menu input, a menu key twice, a pad button twice
    // in one side's list.
    let menu_escape = text.replace("confirm = \"NumPadEnter\"", "confirm = \"Escape\"");
    assert!(BindingsTable::from_toml(&menu_escape).is_err());
    let menu_twice = text.replace("back = \"Backspace\"", "back = \"NumPadEnter\"");
    assert!(BindingsTable::from_toml(&menu_twice).unwrap_err().contains("duplicate menu key"));
    let pad_twice = text.replacen("button2 = \"TRIANGLE\"", "button2 = \"SQUARE\"", 1);
    assert!(BindingsTable::from_toml(&pad_twice).unwrap_err().contains("duplicate pad button 'SQUARE' in [p1_pad]"));
    let unknown = text.replacen("button2 = \"TRIANGLE\"", "button2 = \"START\"", 1);
    assert!(BindingsTable::from_toml(&unknown).unwrap_err().contains("unknown pad button 'START'"));
}

#[test]
fn the_walks_names_turn_back_into_the_table() {
    let binds = DEFAULT_BINDINGS.binds();
    assert_eq!(binds.p1[0].key, "Right");
    assert_eq!(binds.p1[4].pad, "SQUARE");
    assert_eq!(binds.p2[7].key, "J");
    assert_eq!(binds.menu[2].key, "Space");
    assert_eq!(binds.menu[2].pad, "OPTIONS");
    assert_eq!(binds.cabinet, ["Key5", "Key6", "Key1", "Key2", "Key9"]);
    assert_eq!(DEFAULT_BINDINGS.with_binds(&binds), Ok(DEFAULT_BINDINGS));
    let mut changed = binds;
    changed.p1[4].key = "W";
    changed.p2[9].pad = "L2";
    changed.menu[0].pad = "PS";
    let t = DEFAULT_BINDINGS.with_binds(&changed).unwrap();
    assert_eq!(t.p1.buttons[0], Key::W);
    assert_eq!(t.p2_pad.buttons[5], PadButton::L2);
    assert_eq!(t.menu_pad[0], PadButton::Ps);
    let mut clash = binds;
    clash.p1[4].key = "H"; // P2's right
    assert!(DEFAULT_BINDINGS.with_binds(&clash).is_err());
}

#[test]
fn the_filter_is_a_sixth_menu_binding_on_tab_and_triangle() {
    let t = DEFAULT_BINDINGS;
    assert_eq!((t.menu.filter, t.filter_pad), (Some(Key::Tab), Some(PadButton::Triangle)));
    let text = t.to_toml();
    assert!(text.contains("tab_right = \"E\"\nfilter = \"Tab\"\n"), "{text}");
    assert!(text.contains("tab_right = \"R1\"\nfilter = \"TRIANGLE\""), "{text}");
    assert_eq!(BindingsTable::from_toml(&text), Ok(t));
    let binds = t.binds();
    assert_eq!((binds.menu[5].key, binds.menu[5].pad), ("Tab", "TRIANGLE"));

    // Rebound in the walk, and refused on another menu input's key.
    let mut changed = binds;
    changed.menu[5].key = "F";
    changed.menu[5].pad = "SQUARE";
    let rebound = t.with_binds(&changed).unwrap();
    assert_eq!((rebound.menu.filter, rebound.filter_pad), (Some(Key::F), Some(PadButton::Square)));
    assert_eq!(BindingsTable::from_toml(&rebound.to_toml()), Ok(rebound));
    let mut clash = binds;
    clash.menu[5].key = "Q";
    assert!(t.with_binds(&clash).unwrap_err().contains("duplicate menu key"));
    let explicit = text.replace("filter = \"Tab\"", "filter = \"Enter\"");
    assert!(BindingsTable::from_toml(&explicit).unwrap_err().contains("duplicate menu key"));
}

#[test]
fn an_older_file_without_the_filter_takes_tab_and_triangle_or_leaves_it_unbound_where_they_clash() {
    let without = |text: &str| -> String { text.lines().filter(|l| !l.starts_with("filter")).map(|l| format!("{l}\n")).collect() };
    // Free: the defaults.
    let old = without(&DEFAULT_BINDINGS.to_toml());
    assert!(!old.contains("filter"));
    assert_eq!(BindingsTable::from_toml(&old), Ok(DEFAULT_BINDINGS));

    // Tab already tab left and Triangle already back: nothing is refused
    // or reset, and only the filter starts unbound.
    let clashing = old.replace("tab_left = \"Q\"", "tab_left = \"Tab\"").replace("back = \"CIRCLE\"", "back = \"TRIANGLE\"");
    let t = BindingsTable::from_toml(&clashing).expect("an older file still loads");
    assert_eq!(t.menu.tab_left, Key::Tab);
    assert_eq!(t.menu_pad[1], PadButton::Triangle);
    assert_eq!((t.menu.filter, t.filter_pad), (None, None));
    let mut expected = DEFAULT_BINDINGS;
    expected.menu.tab_left = Key::Tab;
    expected.menu_pad[1] = PadButton::Triangle;
    expected.menu.filter = None;
    expected.filter_pad = None;
    assert_eq!(t, expected, "everything else as the file has it");

    // Saved unbound, it stays unbound, and the walk shows it unbound.
    let saved = t.to_toml();
    assert!(saved.contains("filter = \"\""), "{saved}");
    assert_eq!(BindingsTable::from_toml(&saved), Ok(t));
    let binds = t.binds();
    assert_eq!((binds.menu[5].key, binds.menu[5].pad), ("", ""));
    assert_eq!(t.with_binds(&binds), Ok(t));
    // Set in Controls: the walk's key binds it.
    let mut set = binds;
    set.menu[5].key = "F";
    assert_eq!(t.with_binds(&set).unwrap().menu.filter, Some(Key::F));

    // Only one of the two clashing: the other default stays.
    let key_only = old.replace("tab_left = \"Q\"", "tab_left = \"Tab\"");
    let t = BindingsTable::from_toml(&key_only).unwrap();
    assert_eq!((t.menu.filter, t.filter_pad), (None, Some(PadButton::Triangle)));
}

#[test]
fn an_older_file_with_tab_on_a_player_or_cabinet_key_leaves_only_the_filters_key_unbound() {
    let old: String = DEFAULT_BINDINGS.to_toml().lines().filter(|l| !l.starts_with("filter")).map(|l| format!("{l}\n")).collect();
    // P2's LP on Tab.
    let p2_lp = old.replace("p2_button1 = \"U\"", "p2_button1 = \"Tab\"");
    let t = BindingsTable::from_toml(&p2_lp).expect("an older file still loads");
    let mut expected = DEFAULT_BINDINGS;
    expected.p2.buttons[0] = Key::Tab;
    expected.menu.filter = None;
    assert_eq!(t, expected, "only the filter's key starts unbound");
    assert_eq!(t.filter_pad, Some(PadButton::Triangle));
    // Coin 1 on Tab.
    let coin = old.replace("coin1 = \"Key5\"", "coin1 = \"Tab\"");
    assert_eq!(BindingsTable::from_toml(&coin).unwrap().menu.filter, None);
}

fn frame(pads: [Option<PadState>; 2], seen: [bool; 2], lost: [bool; 2]) -> PadFrame {
    PadFrame { pads, seen, lost, pressed: None, ids: [None; 2] }
}

#[test]
fn each_side_follows_its_device() {
    let none = PadFrame::default();
    let pad = Some(PadState::default());
    let one = frame([pad, None], [true, false], [false; 2]);
    let lost = frame([None, None], [true, false], [true, false]);
    let mut claims = PadClaims::default();
    assert_eq!(source(Device::Auto, 0, &none, &claims), Source::Keyboard, "AUTO is the keyboard until a pad is pressed");
    claims.update([Device::Auto; 2], &one, true);
    assert_eq!(source(Device::Auto, 0, &one, &claims), Source::Keyboard, "a connected pad that is silent claims nothing");
    let pressed = frame([Some(PadState::holding(&[PadButton::Cross])), None], [true, false], [false; 2]);
    claims.update([Device::Auto; 2], &pressed, true);
    assert_eq!(source(Device::Auto, 0, &pressed, &claims), Source::Pad(0), "then P1 takes the pad pressed");
    assert_eq!(source(Device::Auto, 1, &pressed, &claims), Source::Keyboard, "and P2 stays on the keyboard");
    claims.update([Device::Auto; 2], &lost, true);
    assert_eq!(source(Device::Auto, 0, &lost, &claims), Source::Idle, "a lost pad idles its side");
    assert_eq!(source(Device::Keyboard, 0, &one, &claims), Source::Keyboard);
    assert_eq!(source(Device::Pad1, 1, &one, &claims), Source::Pad(0), "the Controls tab swaps the pads");
    assert_eq!(source(Device::Pad2, 0, &one, &claims), Source::Idle, "a pad never seen idles its side");
}

fn pressed_pad() -> Option<PadState> {
    Some(PadState::holding(&[PadButton::Square]))
}

fn silent_pad() -> Option<PadState> {
    Some(PadState::default())
}

/// Claims after the pads' baseline frame: both pads connected and silent.
fn primed() -> PadClaims {
    let mut claims = PadClaims::default();
    claims.update([Device::Auto; 2], &frame([silent_pad(), silent_pad()], [true, true], [false; 2]), true);
    claims
}

fn step(t: &BindingsTable, claims: &mut PadClaims, devices: [Device; 2], pads: &PadFrame, keys: &[Key]) -> sf_engine::front::FrameInputs {
    frame_inputs_from(t, devices, pads, claims, |k| keys.contains(&k), None)
}

#[test]
fn a_silent_pad_claims_nothing_and_the_arrows_drive_p1_until_a_pad_is_pressed() {
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    let both_silent = frame([silent_pad(), silent_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &both_silent, &[Key::Right, Key::A, Key::U]);
    assert_eq!(i.p1.directions, [true, false, false, false], "the arrows drive P1");
    assert!(i.p1.buttons[0] && i.p2.buttons[0], "and the keyboard drives both sides");
    assert_eq!(i.pads, [None, None], "no pad drives a side");
    assert!(claims.take_new().is_empty());

    // The second pad is pressed: it claims P1, the first, silent pad drives
    // nothing, and the arrows no longer move P1.
    let second = frame([silent_pad(), pressed_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &second, &[Key::Right, Key::A, Key::U]);
    assert_eq!(claims.take_new(), vec![(0, 1)], "P1 is claimed by PAD 2");
    assert!(i.p1.buttons[0], "P1 is driven by the second pad (Square is LP) on the frame it is pressed");
    assert_eq!(i.p1.directions, [false; 4], "the arrows drive nothing on P1");
    assert!(i.pads[0].is_some() && i.pads[1].is_none());
    assert!(i.p2.buttons[0], "P2 is still on the keyboard");
    // It stays P1's with the button let go and the silent pad still silent.
    let rest = frame([silent_pad(), silent_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &rest, &[Key::Right]);
    assert_eq!((i.p1.directions, i.p1.buttons), ([false; 4], [false; 6]));
    assert!(claims.take_new().is_empty());
}

#[test]
fn a_different_pad_pressed_later_claims_p2_and_the_p1_pad_pressed_again_does_not() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    let first = frame([pressed_pad(), silent_pad()], [true, true], [false; 2]);
    step(&t, &mut claims, [Device::Auto; 2], &first, &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    // The P1 pad pressed again claims nothing: P2 stays on the keyboard.
    let again = frame([pressed_pad(), silent_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &again, &[Key::U]);
    assert!(claims.take_new().is_empty(), "the P1 pad does not claim P2");
    assert!(i.p2.buttons[0] && i.pads[1].is_none(), "P2 is still the keyboard's");
    // The other pad pressed: P2's.
    let other = frame([silent_pad(), pressed_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &other, &[Key::U]);
    assert_eq!(claims.take_new(), vec![(1, 1)], "P2 is claimed by PAD 2");
    assert!(i.p2.buttons[0], "driven by the pad (Square is LP), not the key");
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), silent_pad()], [true, true], [false; 2]), &[Key::U]);
    assert_eq!(i.p2.buttons, [false; 6], "the keyboard never drives a claimed side");
}

#[test]
fn two_pads_pressed_on_one_frame_go_in_pad_order() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    let both = frame([pressed_pad(), pressed_pad()], [true, true], [false; 2]);
    step(&t, &mut claims, [Device::Auto; 2], &both, &[]);
    assert_eq!(claims.take_new(), vec![(0, 0), (1, 1)]);
}

#[test]
fn the_stick_claims_only_past_its_deadzone() {
    assert_eq!(stick_past_deadzone(0.5, -0.5), [false; 4], "a stick at the edge of the deadzone is at rest");
    assert_eq!(stick_past_deadzone(0.1, 0.0), [false; 4]);
    assert_eq!(stick_past_deadzone(0.6, 0.0), [true, false, false, false]);
    assert_eq!(stick_past_deadzone(0.0, -0.9), [false, false, true, false], "down is y below the deadzone");
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    let mut idle_stick = PadState::default();
    idle_stick.stick = stick_past_deadzone(0.2, -0.3);
    step(&t, &mut claims, [Device::Auto; 2], &frame([Some(idle_stick), None], [true, false], [false; 2]), &[]);
    assert!(claims.take_new().is_empty(), "a stick inside its deadzone claims nothing");
    let mut pushed = PadState::default();
    pushed.stick = stick_past_deadzone(0.9, 0.0);
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([Some(pushed), None], [true, false], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    assert_eq!(i.p1.directions, [true, false, false, false]);
}

#[test]
fn a_claimed_pad_lost_idles_its_side_with_the_notice_and_a_pad_pressed_claims_it_again() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    let keys = [Key::Right, Key::A];
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([None, None], [true, false], [true, false]), &keys);
    assert_eq!(i.pad_lost, [true, false], "the notice, on the frame it is lost");
    assert_eq!((i.p1.directions, i.p1.buttons), ([false; 4], [false; 6]), "the keyboard does not take over");
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([None, None], [true, false], [false; 2]), &keys);
    assert_eq!(i.pad_lost, [false; 2], "on one frame only");
    assert_eq!(i.p1.buttons, [false; 6], "still idle");
    // The pad comes back and is silent: still idle. Pressed: P1's again.
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), None], [true, false], [false; 2]), &keys);
    assert_eq!(i.p1.buttons, [false; 6]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &keys);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    assert!(i.p1.buttons[0]);
}

#[test]
fn fixed_devices_keep_their_meaning_and_claim_nothing() {
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    let pads = frame([pressed_pad(), pressed_pad()], [true, true], [false; 2]);
    // KEYBOARD for both: the pads are pressed and drive nothing.
    let i = step(&t, &mut claims, [Device::Keyboard; 2], &pads, &[Key::Right]);
    assert!(claims.take_new().is_empty());
    assert_eq!(i.p1.directions, [true, false, false, false]);
    assert_eq!(i.pads, [None, None]);
    // PAD 2 and PAD 1 swapped, with no claim and even when silent.
    let silent = frame([silent_pad(), silent_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, [Device::Pad2, Device::Pad1], &silent, &[Key::Right]);
    assert!(i.pads[0].is_some() && i.pads[1].is_some(), "a fixed side drives from its pad without a press");
    assert_eq!(i.p1.directions, [false; 4]);
    // P1 on PAD 1 fixed, P2 AUTO: PAD 1 pressed does not also claim P2; PAD 2 pressed does.
    let i = step(&t, &mut claims, [Device::Pad1, Device::Auto], &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[Key::U]);
    assert!(claims.take_new().is_empty(), "the pad a fixed side uses is not claimed again");
    assert!(i.p2.buttons[0], "P2 stays on the keyboard");
    step(&t, &mut claims, [Device::Pad1, Device::Auto], &frame([silent_pad(), pressed_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(1, 1)]);
    // A fixed pad lost reports its notice as before.
    let i = step(&t, &mut claims, [Device::Pad2, Device::Keyboard], &frame([None, None], [true, true], [false, true]), &[]);
    assert_eq!(i.pad_lost, [true, false]);
}

#[test]
fn a_window_without_focus_claims_nothing_and_a_side_set_to_a_fixed_device_forgets_its_claim() {
    let silent = frame([silent_pad(), None], [true, false], [false; 2]);
    let pressed = frame([pressed_pad(), None], [true, false], [false; 2]);
    let mut claims = primed();
    claims.update([Device::Auto; 2], &pressed, false);
    assert!(claims.take_new().is_empty(), "a press in another window claims nothing");
    claims.update([Device::Auto; 2], &silent, true);
    claims.update([Device::Auto; 2], &pressed, true);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    claims.update([Device::Keyboard, Device::Auto], &silent, true);
    claims.update([Device::Auto; 2], &silent, true);
    assert_eq!(source(Device::Auto, 0, &silent, &claims), Source::Keyboard);
}

fn stuck_axis() -> Option<PadState> {
    let mut pad = PadState::default();
    pad.stick = stick_past_deadzone(0.0, -1.0);
    Some(pad)
}

#[test]
fn a_pad_connected_with_an_axis_stuck_at_an_extreme_never_claims() {
    // A virtual pad such as vJoy: its axis sits at -1.0 from the first frame.
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    for _ in 0..5 {
        let i = step(&t, &mut claims, [Device::Auto; 2], &frame([stuck_axis(), silent_pad()], [true, true], [false; 2]), &[Key::Right]);
        assert!(claims.take_new().is_empty());
        assert_eq!(i.p1.directions, [true, false, false, false], "the arrows still drive P1");
        assert_eq!(i.pads, [None, None]);
    }
    // The real pad beside it, pressed, is P1's.
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([stuck_axis(), pressed_pad()], [true, true], [false; 2]), &[Key::Right]);
    assert_eq!(claims.take_new(), vec![(0, 1)]);
    assert_eq!(i.p1.directions, [false; 4], "the stuck pad drives nothing");
    // Only once released and pushed again does the stuck one claim (P2).
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([stuck_axis(), silent_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(1, 0)]);
}

#[test]
fn a_pad_connected_with_a_button_held_claims_only_after_a_release_and_a_new_press() {
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    for _ in 0..3 {
        step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &[]);
        assert!(claims.take_new().is_empty(), "held since connection");
    }
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), None], [true, false], [false; 2]), &[]);
    assert!(claims.take_new().is_empty(), "the release claims nothing");
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)], "a new press does");
    assert!(i.p1.buttons[0]);
    // A held pad that presses another button is a change too.
    let mut claims = PadClaims::default();
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &[]);
    let two = Some(PadState::holding(&[PadButton::Square, PadButton::Cross]));
    step(&t, &mut claims, [Device::Auto; 2], &frame([two, None], [true, false], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
}

#[test]
fn a_normal_pad_claims_on_its_first_press_after_its_baseline_frame() {
    let t = DEFAULT_BINDINGS;
    let mut claims = PadClaims::default();
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), None], [true, false], [false; 2]), &[]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), None], [true, false], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    assert!(i.p1.buttons[0], "on the frame of the press");
}

#[test]
fn a_reconnected_pad_needs_a_fresh_press() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([None, silent_pad()], [true, true], [true, false]), &[]);
    // It comes back with the button held: its baseline, no claim.
    for _ in 0..2 {
        let i = step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[Key::Right]);
        assert!(claims.take_new().is_empty());
        assert_eq!(i.p1.buttons, [false; 6], "P1 is idle");
    }
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    // Lost and back on the same frame: the frame is the baseline too.
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), silent_pad()], [true, true], [true, false]), &[]);
    assert!(claims.take_new().is_empty());
}

#[test]
fn the_pad_driving_each_side_and_the_log_line() {
    let mut claims = primed();
    let pads = frame([silent_pad(), pressed_pad()], [true, true], [false; 2]);
    assert_eq!(driving_pads([Device::Auto; 2], &pads, &claims), [None, None], "nothing claimed yet");
    claims.update([Device::Auto; 2], &pads, true);
    assert_eq!(driving_pads([Device::Auto; 2], &pads, &claims), [Some(1), None]);
    assert_eq!(driving_pads([Device::Pad1, Device::Pad2], &pads, &claims), [Some(0), Some(1)], "a fixed side names its pad");
    assert_eq!(driving_pads([Device::Keyboard, Device::Pad2], &frame([None, None], [true, true], [false; 2]), &claims), [None, None], "a lost pad drives nothing");
    assert_eq!(claim_note(0, 1, "Wireless Controller"), "P1 claimed by PAD 2: Wireless Controller");
    assert_eq!(claim_note(1, 0, "vJoy Device"), "P2 claimed by PAD 1: vJoy Device");
}

#[test]
fn a_pad_side_reads_its_pad_and_the_keyboard_never_takes_over() {
    let t = DEFAULT_BINDINGS;
    let held = PadState::holding(&[PadButton::Square, PadButton::DpadDown, PadButton::Cross, PadButton::Options]);
    let pads = frame([Some(held), None], [true, false], [false; 2]);
    // The keyboard holds P1's Right and LP and P2's LP.
    let keys = [Key::Right, Key::A, Key::U];
    let mut claims = primed();
    let i = step(&t, &mut claims, [Device::Auto; 2], &pads, &keys);
    assert_eq!(i.p1.directions, [false, false, true, false], "P1's stick is the pad's d-pad, not the arrows");
    assert_eq!(i.p1.buttons, [true, false, false, true, false, false], "Square is LP, Cross is LK");
    assert!(i.p2.buttons[0], "P2 is on the keyboard");
    let menu = i.pads[0].expect("P1's pad menu buttons");
    assert!(menu.confirm && menu.start && !menu.back, "Cross confirms, Options is Start");
    assert_eq!(i.pads[1], None);
    assert!(i.cabinet[2], "Options is P1's start on the cabinet");
    assert!(!i.cabinet[0]);

    // PAD 1 lost: the frame reports it, P1 idles though the keys are held.
    let lost = frame([None, None], [true, false], [true, false]);
    let i = step(&t, &mut claims, [Device::Auto; 2], &lost, &keys);
    assert_eq!(i.pad_lost, [true, false]);
    assert_eq!((i.p1.directions, i.p1.buttons), ([false; 4], [false; 6]));
    let i = step(&t, &mut claims, [Device::Auto; 2], &frame([None, None], [true, false], [false; 2]), &keys);
    assert_eq!(i.pad_lost, [false, false], "lost on one frame only");
    assert_eq!(i.p1.buttons, [false; 6], "still idle");

    // The left stick moves whatever the d-pad is bound to; Share is a coin.
    let mut stick = PadState::holding(&[PadButton::Share]);
    stick.stick = [true, false, false, true];
    let i = step(&t, &mut claims, [Device::Keyboard, Device::Pad1], &frame([Some(stick), None], [true, false], [false; 2]), &[]);
    assert_eq!(i.p2.directions, [true, false, false, true]);
    assert!(i.cabinet[1], "Share is P2's coin");
}

#[test]
fn the_first_press_of_a_frame_is_named() {
    let t = DEFAULT_BINDINGS;
    let mut pads = PadFrame::default();
    let mut claims = PadClaims::default();
    assert_eq!(frame_inputs_from(&t, [Device::Auto; 2], &pads, &mut claims, |_| false, Some(Key::W)).press, Some(Press::Key("W")));
    pads.pressed = Some(PadButton::Triangle);
    assert_eq!(frame_inputs_from(&t, [Device::Auto; 2], &pads, &mut claims, |_| false, None).press, Some(Press::Pad("TRIANGLE")));
    assert_eq!(
        frame_inputs_from(&t, [Device::Auto; 2], &pads, &mut claims, |_| false, Some(Key::Escape)).press,
        Some(Press::Key("Escape")),
        "a key wins a tie, and Esc is reported for the walk"
    );
    let _ = DEFAULT_MENU_PAD;
}

#[test]
fn a_pad_keeps_its_side_when_the_device_setting_is_scrolled_away_and_back() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    let pad0 = frame([pressed_pad(), silent_pad()], [true, true], [false; 2]);
    let silent = frame([silent_pad(), silent_pad()], [true, true], [false; 2]);
    step(&t, &mut claims, [Device::Auto; 2], &pad0, &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
    // P1 DEVICE is scrolled to KEYBOARD with the pad itself, which is pressed
    // on the way: P2 is AUTO and open, so it is P2's for now.
    step(&t, &mut claims, [Device::Keyboard, Device::Auto], &silent, &[]);
    step(&t, &mut claims, [Device::Keyboard, Device::Auto], &pad0, &[]);
    step(&t, &mut claims, [Device::Keyboard, Device::Auto], &silent, &[]);
    // Back on AUTO: the pad's next press returns it to P1, and P2 is free again.
    step(&t, &mut claims, [Device::Auto; 2], &silent, &[]);
    claims.take_new();
    let i = step(&t, &mut claims, [Device::Auto; 2], &pad0, &[Key::U]);
    assert_eq!(claims.take_new(), vec![(0, 0)], "the pad is P1 again");
    assert!(i.p1.buttons[0] && i.p2.buttons[0], "P1 from the pad, P2 back on the keyboard");
    assert_eq!(driving_pads([Device::Auto; 2], &pad0, &claims), [Some(0), None]);
}

#[test]
fn a_pad_lost_and_back_returns_to_its_own_side_even_when_the_other_side_is_open() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    step(&t, &mut claims, [Device::Auto; 2], &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([silent_pad(), pressed_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0), (1, 1)]);
    // The P1 pad is lost and stays away; the P2 pad is lost and back, and
    // pressed, while P1 is AUTO and open: it is P2 again, not P1.
    step(&t, &mut claims, [Device::Auto; 2], &frame([None, None], [true, true], [true, true]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([None, silent_pad()], [true, true], [false; 2]), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &frame([None, pressed_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(1, 1)], "back to P2, not the open P1");
}

#[test]
fn two_pads_lost_and_back_in_the_other_order_keep_their_sides() {
    let t = DEFAULT_BINDINGS;
    let ids = |a: usize, b: usize| PadFrame { ids: [Some(a), Some(b)], ..PadFrame::default() };
    let with = |pads: [Option<PadState>; 2], lost: [bool; 2], a: usize, b: usize| PadFrame { pads, lost, seen: [true; 2], ..ids(a, b) };
    let mut claims = PadClaims::default();
    // Physical pads 7 and 3 hold numbers 0 and 1: 7 is pressed first (P1), then 3 (P2).
    step(&t, &mut claims, [Device::Auto; 2], &with([silent_pad(), silent_pad()], [false; 2], 7, 3), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([pressed_pad(), silent_pad()], [false; 2], 7, 3), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([silent_pad(), pressed_pad()], [false; 2], 7, 3), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0), (1, 1)]);
    // Both are lost. Pad 3 returns first and takes number 0, then pad 7 takes number 1.
    step(&t, &mut claims, [Device::Auto; 2], &with([None, None], [true, true], 7, 3), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([silent_pad(), None], [false; 2], 3, 7), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([silent_pad(), silent_pad()], [false; 2], 3, 7), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([pressed_pad(), silent_pad()], [false; 2], 3, 7), &[]);
    step(&t, &mut claims, [Device::Auto; 2], &with([silent_pad(), pressed_pad()], [false; 2], 3, 7), &[]);
    assert_eq!(claims.take_new(), vec![(1, 0), (0, 1)], "pad 3 is P2's and pad 7 is P1's, whichever number they hold");
}

#[test]
fn a_fixed_setting_wins_so_one_pad_never_drives_both_sides() {
    let t = DEFAULT_BINDINGS;
    let mut claims = primed();
    let pads = frame([silent_pad(), pressed_pad()], [true, true], [false; 2]);
    step(&t, &mut claims, [Device::Auto; 2], &pads, &[]);
    assert_eq!(claims.take_new(), vec![(0, 1)], "P1 is claimed by PAD 2");
    // P2 DEVICE is set to PAD 2: the setting keeps the pad, P1 goes back to the keyboard.
    let devices = [Device::Auto, Device::Pad2];
    let silent = frame([silent_pad(), silent_pad()], [true, true], [false; 2]);
    let i = step(&t, &mut claims, devices, &silent, &[Key::Right]);
    assert_eq!(i.p1.directions, [true, false, false, false], "P1 is on the keyboard");
    assert!(i.pads[0].is_none() && i.pads[1].is_some(), "only P2 is on the pad");
    assert_eq!(source(Device::Auto, 0, &silent, &claims), Source::Keyboard);
    assert_eq!(driving_pads(devices, &silent, &claims), [None, Some(1)]);
    // The Controls tab names the pad once, on P2's row.
    let mut settings = Settings::default();
    settings.devices = devices;
    let mut screen = SettingsScreen::open(MatchConfig::default(), settings);
    screen.set_pad_names([Some("First Pad".to_owned()), Some("Wireless Controller".to_owned())], driving_pads(devices, &silent, &claims));
    assert_eq!(screen.value(Row::Device(0)), "AUTO");
    assert_eq!(screen.value(Row::Device(1)), "PAD 2: WIRELESS CONTROLLER");
    // The other pad, pressed, claims P1.
    step(&t, &mut claims, devices, &frame([pressed_pad(), silent_pad()], [true, true], [false; 2]), &[]);
    assert_eq!(claims.take_new(), vec![(0, 0)]);
}
