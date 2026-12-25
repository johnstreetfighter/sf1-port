//! Save states: from a machine put back to an earlier frame, the same
//! inputs give the same state, picture and sound commands again.

use sf_scenario::fixture::FightFixture;
use std::path::PathBuf;

use lifted_engine::fight::FightMachine;
use sf_scenario::romset::load_assets;
use sf_scenario::run::{apply_inputs, scenario_dsw, scenario_input_events, PowerOnMachine, INPUTS};
use sf_video::render::render_frame;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

fn load_test_assets() -> sf_scenario::romset::Assets {
    let root = workspace_root();
    let roms = root.join("tools/reference/local/roms/sf");
    let manifest = root.join("tools/reference/rom-manifest.json");
    load_assets(&roms, &manifest).expect("local ROM set should load")
}

#[test]
#[ignore = "needs MAME captures move-run-a; run via tools/reference/milestone0.py"]
fn deterministic_snapshot_round_trip_fight_and_power_on_machines() {
    let root = workspace_root();
    let fixture = root.join("tools/reference/local/captures/move-run-a");
    let scenario = root.join("tools/reference/scenarios/sf_hadoken_01.json");
    let assets = load_test_assets();

    // Part A: FightMachine save at frame N=2475, advance 60 frames to N+60=2535,
    // restore N, re-simulate 60 frames with identical inputs, verify bit-identical state, pixels, and audio latches.
    let mut m = FightMachine::from_checkpoint_2450_with_program(&fixture, assets.maincpu.clone())
        .expect("checkpoint-2450 fixture");
    let (dsw1, dsw2) = scenario_dsw(&scenario).expect("scenario dsw");
    m.set_dsw(dsw1, dsw2);
    let events = scenario_input_events(&scenario).expect("scenario input events");
    let mut next = 0usize;
    let mut held = [false; INPUTS];

    let frame_n = 2475u32;
    while m.state.frame < frame_n {
        let f = m.state.frame + 1;
        while next < events.len() && events[next].0 < f {
            held[events[next].1] = events[next].2;
            next += 1;
        }
        apply_inputs(&mut m, &held);
        m.step();
    }

    let snapshot_n = m.save_snapshot();
    let saved_next = next;
    let saved_held = held;

    let mut latches_pass_1 = Vec::with_capacity(60);
    for _ in 0..60 {
        let f = m.state.frame + 1;
        while next < events.len() && events[next].0 < f {
            held[events[next].1] = events[next].2;
            next += 1;
        }
        apply_inputs(&mut m, &held);
        m.step();
        latches_pass_1.push((
            m.state.frame,
            m.state.sound_latch,
            m.state.latch_cycles,
            m.latch_writes().to_vec(),
        ));
    }
    let state_pass_1 = m.save_snapshot();
    let pixels_pass_1 = render_frame(&assets, &m.scene()).argb;

    // Restore snapshot at frame N and re-simulate the exact 60 frames to N+60.
    m.restore_snapshot(&snapshot_n);
    next = saved_next;
    held = saved_held;
    assert_eq!(m.state.frame, frame_n);

    let mut latches_pass_2 = Vec::with_capacity(60);
    for _ in 0..60 {
        let f = m.state.frame + 1;
        while next < events.len() && events[next].0 < f {
            held[events[next].1] = events[next].2;
            next += 1;
        }
        apply_inputs(&mut m, &held);
        m.step();
        latches_pass_2.push((
            m.state.frame,
            m.state.sound_latch,
            m.state.latch_cycles,
            m.latch_writes().to_vec(),
        ));
    }
    let state_pass_2 = m.save_snapshot();
    let pixels_pass_2 = render_frame(&assets, &m.scene()).argb;

    assert_eq!(
        state_pass_1, state_pass_2,
        "FightMachine snapshot round-trip must produce bit-identical state at N+60"
    );
    assert_eq!(
        pixels_pass_1, pixels_pass_2,
        "FightMachine snapshot round-trip must produce bit-identical pixels at N+60"
    );
    assert_eq!(
        latches_pass_1, latches_pass_2,
        "FightMachine snapshot round-trip must produce bit-identical audio latches across N..=N+60"
    );

    // Part B: PowerOnMachine save at frame N=100, advance 60 frames to N+60=160,
    // restore N, re-simulate 60 frames to 160, verify bit-identical state, pixels, and audio latches.
    let mut pm = PowerOnMachine::new(assets.maincpu.clone());
    for _ in 0..100 {
        pm.step();
    }
    let pm_snap_n = pm.save_snapshot();
    let mut pm_latches_1 = Vec::with_capacity(60);
    for i in 0..60 {
        pm.set_cabinet_inputs(i == 10, false, i == 30, false, false);
        pm.step();
        pm_latches_1.push((
            pm.state.frame,
            pm.state.sound_latch,
            pm.state.latch_cycles,
            pm.latch_writes().to_vec(),
        ));
    }
    let pm_end_1 = pm.save_snapshot();
    let pm_pixels_1 = render_frame(&assets, &pm.scene()).argb;

    pm.restore_snapshot(&pm_snap_n);
    assert_eq!(pm.state.frame, 100);
    let mut pm_latches_2 = Vec::with_capacity(60);
    for i in 0..60 {
        pm.set_cabinet_inputs(i == 10, false, i == 30, false, false);
        pm.step();
        pm_latches_2.push((
            pm.state.frame,
            pm.state.sound_latch,
            pm.state.latch_cycles,
            pm.latch_writes().to_vec(),
        ));
    }
    let pm_end_2 = pm.save_snapshot();
    let pm_pixels_2 = render_frame(&assets, &pm.scene()).argb;

    assert_eq!(
        pm_end_1, pm_end_2,
        "PowerOnMachine snapshot round-trip must produce bit-identical state at N+60"
    );
    assert_eq!(
        pm_pixels_1, pm_pixels_2,
        "PowerOnMachine snapshot round-trip must produce bit-identical pixels at N+60"
    );
    assert_eq!(pm_latches_1, pm_latches_2, "PowerOnMachine snapshot round-trip must produce bit-identical audio latches across N..=N+60");
}
