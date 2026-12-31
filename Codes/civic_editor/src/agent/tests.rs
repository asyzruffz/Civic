use super::commands::{Request, state};
use crate::{tests::Fixture, viewport::View};
use civic_client::VisualCatalog;
use serde_json::{Value, json};

mod cli {
    use super::super::cli::Submission;
    use crate::cli::{Args, Command};
    use clap::Parser;
    use serde_json::{Value, json};

    pub(super) fn parse(args: &[&str]) -> Result<Value, String> {
        let args = Args::try_parse_from(
            ["civic_editor", "--send", "my session"]
                .into_iter()
                .chain(args.iter().copied()),
        )
        .map_err(|e| e.to_string())?;
        let Some(Command::Send { dir, command }) = args.command else {
            panic!("expected send")
        };
        assert_eq!(dir, std::path::Path::new("my session"));
        let Submission::Single(value) = command.submission()? else {
            panic!("expected request")
        };
        Ok(value)
    }

    #[test]
    fn scoped_views_validate_the_target_and_depth() {
        let layout = parse(&[
            "layout",
            "--focus",
            "display/chair",
            "--span",
            "12",
            "--depth",
            "6",
        ])
        .unwrap();
        assert_eq!(layout["focus"], "display/chair");
        assert_eq!(layout["camera"]["depth"], 6.);
        assert!(parse(&["layout", "--span", "4"]).is_err());
        assert!(
            parse(&[
                "layout", "--center", "0", "0", "0", "--focus", "chair", "--span", "4"
            ])
            .is_err()
        );
        assert!(parse(&["layout", "--focus", "desk", "--span", "5", "--depth", "-1"]).is_err());
    }

    #[test]
    fn custom_camera_preserves_negative_angles_and_explicit_false() {
        let request = parse(&[
            "view", "--angle", "-35", "15", "--center", "0", "0.5", "-2", "--span", "3",
            "--solids", "--review", "false",
        ])
        .unwrap();
        assert_eq!(
            request["camera"],
            json!({"center":[0.0,0.5,-2.0],"span":3.0})
        );
        assert_eq!(request["angle"], json!([-35.0, 15.0]));
        assert_eq!(request["review"], false);
        assert_eq!(request["solids"], true);
        assert!(parse(&["view", "--span", "3"]).is_err());
    }

    #[test]
    fn invalid_batches_fail_before_reaching_the_session() {
        let edit = ["edit", "counter", "--revision", "7", "--remove-box"];
        for extra in [
            vec!["--add-box"],
            vec!["--then", "mesh --scale 1 2"],
            vec!["--then", "mesh --translation NaN 1 1"],
        ] {
            assert!(parse(&[edit.as_slice(), extra.as_slice()].concat()).is_err());
        }
        assert!(parse(&["edit", "counter", "--offset", "0", "0", "0"]).is_err());
    }

    #[test]
    fn legacy_json_and_typed_commands_share_the_same_request() {
        assert_eq!(
            parse(&["open", "props.stall"]).unwrap(),
            parse(&[r#"{"op":"open","key":"props.stall"}"#]).unwrap()
        );
    }

    #[test]
    fn box_and_capsule_commands_are_shape_specific() {
        let new_box = parse(&["edit", "mesh", "--revision", "1", "--add-box"]).unwrap();
        assert!(parse(&["edit", "mesh", "--revision", "1", "--add-collider"]).is_err());
        assert_eq!(new_box["changes"][0]["add_box"], true);
        let capsule = parse(&[
            "edit",
            "mesh",
            "--revision",
            "1",
            "--add-capsule",
            "--radius",
            "0.5",
            "--half-segment",
            "1.0",
        ])
        .unwrap();
        assert_eq!(capsule["changes"][0]["add_capsule"], true);
        assert_eq!(capsule["changes"][0]["radius"], 0.5);
        let sphere = parse(&[
            "edit",
            "mesh",
            "--revision",
            "1",
            "--add-sphere",
            "--radius",
            "0.7",
        ])
        .unwrap();
        assert_eq!(sphere["changes"][0]["add_sphere"], true);
        assert!((sphere["changes"][0]["radius"].as_f64().unwrap() - 0.7).abs() < 1e-6);
    }

    pub(super) fn replacement(revision: u64) -> Value {
        parse(&[
            "edit",
            "counter",
            "--revision",
            &revision.to_string(),
            "--add-box",
            "--rename",
            "upper",
            "--offset",
            "0",
            "0.3",
            "0",
            "--half-size",
            "0.2",
            "0.3",
            "0.1",
            "--then",
            "counter --remove-box --rotation-degrees 25 10 -80",
            "--then",
            "upper --translation -1.5 2 0",
        ])
        .unwrap()
    }
}

#[test]
fn compose_align_review_and_extract_local_placements() {
    let fixture = Fixture::new();
    let mut lib = fixture.load();
    let apply = |lib: &mut crate::document::Library, args: &[&str]| {
        let mut args = args.to_vec();
        let revision = lib.content_revision.to_string();
        args.extend(["--revision", &revision]);
        serde_json::from_value::<Request>(cli::parse(&args)?)
            .unwrap()
            .apply(
                lib,
                &mut View::default(),
                &fixture.codec(),
                &VisualCatalog::default(),
            )
    };
    assert!(apply(&mut lib, &["new", "../escape"]).is_err());
    apply(&mut lib, &["new", "showroom"]).unwrap();
    apply(
        &mut lib,
        &[
            "edit",
            "aisle",
            "--new",
            "--guide",
            "reserve",
            "--group",
            "visitor",
            "--scale",
            "14",
            "2",
            "2",
            "--translation",
            "4",
            "0",
            "3",
            "--rotation-degrees",
            "0",
            "90",
            "0",
            "--then",
            "chair --place props.stall --relative-to aisle --translation 0 0 3",
        ],
    )
    .unwrap();
    let report = crate::layout::Report::inspect(&lib, None).unwrap();
    assert!(report.conflicts.is_empty());
    let chair = lib.members.iter().find(|m| m.path == "chair").unwrap();
    assert!(
        chair
            .pose
            .translation()
            .abs_diff_eq(bevy::prelude::Vec3::new(7., 0., 3.), 0.0001)
    );
    let bad = apply(
        &mut lib,
        &[
            "edit",
            "chair",
            "--move-by",
            "-3",
            "0",
            "0",
            "--check-in",
            "showroom",
        ],
    );
    assert!(bad.unwrap_err().contains("obstruction"));
    assert!(apply(&mut lib, &["edit", "chair", "--link", "showroom"]).is_err());
    apply(&mut lib, &["extract", "seating", "chair"]).unwrap();
    assert_eq!(lib.selected, "seating");
    apply(&mut lib, &["edit", "seating", "--delete"]).unwrap();
    assert_eq!(lib.members.len(), 1);
    apply(&mut lib, &["undo"]).unwrap();
    assert!(lib.members.iter().any(|m| m.path == "seating/chair"));
}

#[test]
fn collider_batch_is_atomic_revision_checked_and_undoable() {
    let fixture = Fixture::new();
    let mut lib = fixture.load();
    lib.open("props.stall").unwrap();
    let before = state(&lib, json!({}));
    let revision = lib.content_revision;
    let apply = |lib: &mut crate::document::Library, request: Value| {
        serde_json::from_value::<Request>(request).unwrap().apply(
            lib,
            &mut View::default(),
            &fixture.codec(),
            &VisualCatalog::default(),
        )
    };
    let add = json!({"id":"counter","add_box":true,"rename":"upper","offset":[0,0.3,0],"half_size":[0.2,0.3,0.1]});
    for bad in [
        json!({"id":"counter","half_size":[1,-1,1]}),
        json!({"id":"nested/counter","translation":[1,2,3]}),
    ] {
        assert!(
            apply(
                &mut lib,
                json!({"op":"edit","revision":revision,"changes":[add,bad]})
            )
            .is_err()
        );
        assert_eq!(state(&lib, json!({})), before);
    }
    let change = cli::replacement(revision);
    apply(&mut lib, change.clone()).unwrap();
    let after = state(&lib, json!({}));
    assert!(
        after["entities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == "upper"
                && e["half_size"].is_array()
                && e["translation"] == json!([-1.5, 2.0, 0.0]))
    );
    assert!(
        after["entities"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == "counter" && e["half_size"].is_null())
    );
    assert_eq!(
        after["entities"].as_array().unwrap().len(),
        before["entities"].as_array().unwrap().len() + 1
    );
    assert!(apply(&mut lib, change).is_err());
    assert!(apply(&mut lib, json!({"op":"close"})).is_err());
    apply(&mut lib, json!({"op":"undo","revision":after["revision"]})).unwrap();
    assert_eq!(state(&lib, json!({}))["entities"], before["entities"]);
    assert!(!lib.active().unwrap().dirty());
}
