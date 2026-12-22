use super::*;

impl Fonts {
    pub(super) fn scene_settings(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        self.section(p, "Scene settings");
        let Some(file) = lib.active() else {
            self.label(p, "Open a scene to see its settings.", 13., MUTED);
            return;
        };
        self.label(p, &lib.active, 17., TEXT);
        self.label(
            p,
            format!(
                "Format {}   ·   {} local entities",
                file.doc.info().version,
                file.doc.entities.len()
            ),
            13.,
            MUTED,
        );
        if lib.startup == lib.active {
            self.label(p, "STARTUP SCENE", 11., MINT);
        } else {
            self.button(p, "Set as startup scene", Action::SetStartup, false);
        }
        rule(p);
        self.section(p, "Selection");
        self.label(
            p,
            format!("{} marked in hierarchy", lib.extraction_selection.len()),
            13.,
            MUTED,
        );
        self.button(
            p,
            "Extract to scene",
            if lib.extraction_selection.is_empty() {
                Action::Disabled
            } else {
                Action::Extract
            },
            false,
        );
        rule(p);
        self.section(p, "Generator");
        self.button(p, "Use marked as pitches", Action::CapturePitches, false);
        if lib.generator.owner == lib.active && !lib.generator.pitches.is_empty() {
            self.label(
                p,
                format!(
                    "{} pitches  /  seed {}",
                    lib.generator.pitches.len(),
                    lib.generator.seed
                ),
                12.,
                MUTED,
            );
            if let Some(pitch) = lib
                .generator
                .pitches
                .iter()
                .find(|pitch| pitch.id == lib.selected)
            {
                self.label(
                    p,
                    format!(
                        "{}  /  {}  /  {}",
                        pitch.id,
                        if lib.generator.disabled.contains(&pitch.id) {
                            "disabled"
                        } else {
                            "enabled"
                        },
                        pitch.pinned.as_deref().unwrap_or("unpinned"),
                    ),
                    12.,
                    MUTED,
                );
            }
            self.label(p, "Use G to select candidate scenes", 12., MUTED);
            for (key, weight) in &lib.generator.candidates {
                self.label(p, key, 12., TEXT);
                p.spawn(row()).with_children(|p| {
                    self.label(p, format!("Weight {weight}"), 12., TEXT);
                    self.button(p, "−", Action::CandidateWeight(key.clone(), -1), false);
                    self.button(p, "+", Action::CandidateWeight(key.clone(), 1), false);
                });
            }
            p.spawn(row()).with_children(|p| {
                self.button(p, "Preview", Action::Generate, false);
                self.button(p, "Reroll", Action::Reroll, false);
            });
            p.spawn(row()).with_children(|p| {
                self.button(p, "Pin", Action::PinPitch, false);
                self.button(p, "Toggle pitch", Action::TogglePitch, false);
            });
            p.spawn(row()).with_children(|p| {
                self.button(p, "Bake", Action::Bake, false);
                self.button(p, "Clear generator", Action::ClearPreview, false);
            });
            for diagnostic in &lib.generator.diagnostics {
                self.label(p, diagnostic, 12., GOLD);
            }
        }
    }
}
