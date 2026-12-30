//! Look catalogue shim over `cps_host::shaders` (ADR 0060).
//!
//! SF1's 11 built-in preset entries and vendored `shaders/` folder stay in
//! this repository.

use std::path::{Path, PathBuf};

use sf_engine::front::settings::{LookName, DEFAULT_LOOK};
use sf_engine::front::tune::SaveLook;

pub use cps_host::shaders::{
    drop_in_dir, find_drop_ins, find_saved, parse_slangp, release, shaders_dir, slangp_text,
    sweep_temp, Base, BuiltIn, Entry, SavedLook,
};

/// The built-in looks, in list order after `OFF`.
pub const BUILT_IN: [BuiltIn; 11] = [
    BuiltIn {
        id: DEFAULT_LOOK,
        name: "ARCADE CABINET",
        preset: "looks/arcade-cabinet.slangp",
    },
    BuiltIn {
        id: "arcade_cabinet_curved",
        name: "ARCADE CABINET (CURVED)",
        preset: "looks/arcade-cabinet-curved.slangp",
    },
    BuiltIn {
        id: "consumer_tv",
        name: "CONSUMER TV",
        preset: "looks/consumer-tv.slangp",
    },
    BuiltIn {
        id: "pro_monitor",
        name: "PRO MONITOR",
        preset: "looks/pro-monitor.slangp",
    },
    BuiltIn {
        id: "curved_tube",
        name: "CURVED TUBE",
        preset: "looks/curved-tube.slangp",
    },
    BuiltIn {
        id: "ntsc_rf",
        name: "NTSC RF",
        preset: "looks/ntsc-rf.slangp",
    },
    BuiltIn {
        id: "tv_480i",
        name: "480i TV",
        preset: "looks/480i-tv.slangp",
    },
    BuiltIn {
        id: "pal_tv",
        name: "PAL TV",
        preset: "looks/pal-tv.slangp",
    },
    BuiltIn {
        id: "home_computer",
        name: "HOME COMPUTER",
        preset: "looks/home-computer.slangp",
    },
    BuiltIn {
        id: "green_monitor",
        name: "GREEN MONITOR",
        preset: "looks/green-monitor.slangp",
    },
    BuiltIn {
        id: "handheld_lcd",
        name: "HANDHELD LCD",
        preset: "looks/handheld-lcd.slangp",
    },
];

pub fn save_look(drop_ins: &Path, request: &SaveLook) -> Result<String, String> {
    let req = cps_host::shaders::SaveLook {
        look: request.look.clone(),
        name: request.name.clone(),
        overrides: request.overrides.clone(),
    };
    cps_host::shaders::save_look(drop_ins, &BUILT_IN, &req)
}

pub fn loadable(preset: &Path, root: &Path) -> Result<PathBuf, String> {
    cps_host::shaders::loadable(preset, root, &BUILT_IN)
}

#[derive(Clone, Debug)]
pub struct Catalogue(cps_host::shaders::Catalogue);

impl Catalogue {
    pub fn built_in(root: &Path) -> Catalogue {
        Catalogue(cps_host::shaders::Catalogue::built_in(
            root,
            &BUILT_IN,
            DEFAULT_LOOK,
        ))
    }

    pub fn discover(root: &Path, drop_ins: &Path) -> Catalogue {
        Catalogue(cps_host::shaders::Catalogue::discover(
            root,
            drop_ins,
            &BUILT_IN,
            DEFAULT_LOOK,
        ))
    }

    pub fn saved(&self) -> Vec<&str> {
        self.0.saved()
    }

    pub fn drop_ins(&self) -> Vec<&str> {
        self.0.drop_ins()
    }

    pub fn looks(&self) -> &[Entry] {
        self.0.looks()
    }

    pub fn names(&self) -> Vec<LookName> {
        self.0
            .names()
            .into_iter()
            .map(|l| LookName {
                id: l.id,
                name: l.name,
            })
            .collect()
    }

    pub fn find(&self, id: &str) -> Option<&Entry> {
        self.0.find(id)
    }

    pub fn known_or_default(&self, id: &str) -> (String, Option<String>) {
        self.0.known_or_default(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn repo_shaders() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shaders")
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sf1-port-shaders-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(dir: &Path, rel: &str) {
        let path = dir.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "shaders = 1\n").unwrap();
    }

    #[test]
    fn every_built_in_preset_is_in_the_vendored_shaders() {
        for b in &BUILT_IN {
            let path = repo_shaders().join(b.preset);
            assert!(path.is_file(), "{} has no preset at {}", b.name, path.display());
        }
    }

    #[test]
    fn built_in_list_and_saved_round_trip() {
        let (root, app) = (scratch("root"), scratch("app"));
        for b in &BUILT_IN {
            touch(&root, b.preset);
        }
        let drop_ins = drop_in_dir(&app);
        let id = save_look(
            &drop_ins,
            &SaveLook {
                look: "pro_monitor".into(),
                name: "MY MONITOR".into(),
                overrides: vec![("glow".into(), 0.5)],
            },
        )
        .unwrap();
        let cat = Catalogue::discover(&root, &drop_ins);
        assert_eq!(cat.saved(), [id.as_str()]);
        assert_eq!(cat.known_or_default("missing").0, DEFAULT_LOOK);
        let resolved = loadable(&drop_ins.join(&id), &root).unwrap();
        assert!(resolved.is_file());
        release(&resolved);
        assert!(!resolved.exists());

        let temp = scratch("sweep");
        for name in ["cps-looks-1", "cps-looks-2-7", "keep-me"] {
            touch(&temp, &format!("{name}/a.slangp"));
        }
        assert_eq!(sweep_temp(&temp, Duration::from_secs(3600)), 0);
        assert_eq!(sweep_temp(&temp, Duration::ZERO), 2);
        for d in [root, app, temp] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
