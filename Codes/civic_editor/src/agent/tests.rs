use super::commands::{Request, state};
use crate::{tests::Fixture, viewport::View};
use civic_client::VisualCatalog;
use serde_json::{Value, json};

mod cli {
    use super::super::cli::Submission;
    use crate::cli::{Args, Command};
    use clap::Parser;
    use serde_json::{Value, json};

    fn parse(args: &[&str]) -> Result<Value, String> {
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
            vec!["--add-collider"],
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

    pub(super) fn replacement(revision: u64) -> Value {
        parse(&[
            "edit",
            "counter",
            "--revision",
            &revision.to_string(),
            "--add-collider",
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
    let add = json!({"id":"counter","add_collider":true,"rename":"upper","offset":[0,0.3,0],"half_size":[0.2,0.3,0.1]});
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
