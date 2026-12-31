//! Command-line forms of the editor's local mailbox requests.
use super::commands::{CameraFrame, Change, Request};
use clap::{ArgGroup, Parser, Subcommand};
use serde_json::Value;
use std::io;

#[derive(Subcommand)]
pub enum AgentCommand {
    /// List scene keys containing the optional filter.
    List {
        #[arg(long)]
        filter: Option<String>,
    },
    /// Open a scene by its catalog key.
    Open { key: String },
    /// Show the active scene, revision, entities and rendered viewport.
    Inspect,
    /// Select an entity by its hierarchy path.
    Select { path: String },
    /// Measure a visual's mesh in its local coordinate system.
    Measure { path: String },
    /// Capture front, side, top and angled views with and without solids.
    Views,
    /// Render a custom orthographic view.
    View {
        /// Camera angles in degrees.
        #[arg(long, value_names = ["YAW", "PITCH"], allow_negative_numbers = true)]
        angle: Option<Vec<f32>>,
        /// World-space center. Omit center and span to fit the scene.
        #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true, requires = "span")]
        center: Option<Vec<f32>>,
        /// Orthographic window height in world units.
        #[arg(long, requires = "center")]
        span: Option<f32>,
        /// Show solid boxes. Use false to hide them.
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        solids: Option<bool>,
        /// Hide handles and markers. Use false to resume manipulation.
        #[arg(long, num_args = 0..=1, default_missing_value = "true")]
        review: Option<bool>,
    },
    /// Edit local entities in a single undo step.
    #[command(
        after_help = "Example: edit seat --revision 3 --half-size 0.2 0.05 0.2 --then 'back --translation 0 0.6 -0.2'"
    )]
    Edit {
        /// Current scene revision returned by inspect.
        #[arg(long)]
        revision: u64,
        #[command(flatten)]
        first: Box<EditArgs>,
        /// Repeat for each additional change, quoting the ID and its flags together.
        #[arg(long, value_name = "ID FLAGS", value_parser = additional_change)]
        then: Vec<EditArgs>,
    },
    /// Undo the last batch or editor change.
    Undo {
        #[arg(long)]
        revision: u64,
    },
    /// Reapply the last undone change.
    Redo {
        #[arg(long)]
        revision: u64,
    },
    /// Validate the active scene and its dependencies.
    Validate,
    /// Validate and save the active scene.
    Save {
        #[arg(long)]
        revision: u64,
    },
    /// Close the editor if all documents are clean.
    Close,
    #[command(external_subcommand)]
    Raw(Vec<String>),
}

#[derive(Clone, Parser)]
#[command(name = "edit", group(
    ArgGroup::new("changes").required(true).multiple(true).args([
        "add_collider", "remove_box", "rename", "translation", "rotation_degrees",
        "scale", "offset", "half_size",
    ])
))]
pub struct EditArgs {
    /// Local entity ID in the active source.
    id: String,
    /// Create a separate box at this entity's transform and edit that new box.
    #[arg(long)]
    add_collider: bool,
    /// Remove only the solid box component.
    #[arg(long, conflicts_with_all = ["add_collider", "offset", "half_size"])]
    remove_box: bool,
    /// Set the resulting entity's local ID.
    #[arg(long)]
    rename: Option<String>,
    /// Position in the source scene.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    translation: Option<Vec<f32>>,
    /// Local rotation in degrees about each axis.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    rotation_degrees: Option<Vec<f32>>,
    /// Nonzero scale factors along each local axis.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    scale: Option<Vec<f32>>,
    /// Box center in entity-local coordinates.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    offset: Option<Vec<f32>>,
    /// Positive box half-extents.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    half_size: Option<Vec<f32>>,
}

// Local IDs and numeric fields contain no whitespace. Reuse the same clap
// parser for each quoted change without invoking a shell.
fn additional_change(input: &str) -> Result<EditArgs, String> {
    EditArgs::try_parse_from(std::iter::once("edit").chain(input.split_whitespace()))
        .map_err(|e| e.to_string())
}

fn coordinates<const N: usize>(values: Vec<f32>) -> Result<[f32; N], String> {
    if values.iter().any(|v| !v.is_finite()) {
        return Err("Coordinates must be finite".into());
    }
    values
        .try_into()
        .map_err(|_| format!("Expected {N} coordinates"))
}

impl EditArgs {
    fn change(self) -> Result<Change, String> {
        Ok(Change {
            id: self.id,
            add_collider: self.add_collider,
            remove_box: self.remove_box,
            rename: self.rename,
            translation: self.translation.map(coordinates).transpose()?,
            rotation_degrees: self.rotation_degrees.map(coordinates).transpose()?,
            scale: self.scale.map(coordinates).transpose()?,
            offset: self.offset.map(coordinates).transpose()?,
            half_size: self.half_size.map(coordinates).transpose()?,
        })
    }
}

pub(super) enum Submission {
    Single(Value),
    Views,
}

impl AgentCommand {
    pub(super) fn submission(self) -> Result<Submission, String> {
        let request = match self {
            Self::List { filter } => Request::List { filter },
            Self::Open { key } => Request::Open { key },
            Self::Inspect => Request::Inspect,
            Self::Measure { path } => Request::Measure { path },
            Self::Select { path } => Request::Select { path },
            Self::View {
                angle,
                center,
                span,
                solids,
                review,
            } => Request::View {
                angle: angle.map(coordinates).transpose()?,
                camera: match (center, span) {
                    (Some(center), Some(span)) if span.is_finite() => Some(CameraFrame {
                        center: coordinates(center)?,
                        span,
                    }),
                    (None, None) => None,
                    _ => return Err("Provide both --center and a finite --span".into()),
                },
                solids,
                review,
            },
            Self::Edit {
                revision,
                first,
                then,
            } => Request::Edit {
                revision,
                changes: std::iter::once(*first)
                    .chain(then)
                    .map(EditArgs::change)
                    .collect::<Result<_, _>>()?,
            },
            Self::Undo { revision } => Request::Undo { revision },
            Self::Redo { revision } => Request::Redo { revision },
            Self::Validate => Request::Validate,
            Self::Save { revision } => Request::Save { revision },
            Self::Close => Request::Close,
            Self::Views => return Ok(Submission::Views),
            Self::Raw(args) => {
                let payload = match args.as_slice() {
                    [s] if s == "-" => {
                        serde_json::from_reader(io::stdin().lock()).map_err(|e| e.to_string())
                    }
                    [s] if s.trim_start().starts_with('{') => {
                        serde_json::from_str(s).map_err(|e| e.to_string())
                    }
                    _ => Err("Unknown agent command. See civic_editor --send --help.".into()),
                }?;
                return Ok(Submission::Single(payload));
            }
        };
        serde_json::to_value(request)
            .map(Submission::Single)
            .map_err(|e| e.to_string())
    }
}
