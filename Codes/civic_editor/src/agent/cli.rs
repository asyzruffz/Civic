//! Command-line forms of the editor's local mailbox requests.
use super::{
    commands::{CameraFrame, Request},
    edits::{Change, GuideChoice},
};
use clap::{ArgGroup, Args, Parser, Subcommand};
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
    /// Create an unsaved scene in the project scene directory.
    New {
        key: String,
        #[arg(long)]
        revision: u64,
    },
    /// Extract local placements into a new linked scene. Save the child before the parent.
    Extract {
        key: String,
        #[arg(required = true)]
        ids: Vec<String>,
        #[arg(long)]
        revision: u64,
    },
    /// Show the active scene, revision, entities and rendered viewport.
    Inspect,
    /// Select an entity by its hierarchy path.
    Select { path: String },
    /// Measure a visual's mesh in its local coordinate system.
    Measure { path: String },
    /// Compare clean and annotated front, side, top and angled views.
    Views {
        #[command(flatten)]
        area: Area,
        /// Use layout guides and conflict markers for the overlay row.
        #[arg(long)]
        layout: bool,
    },
    /// Check the composed scene and capture a top view with layout guides.
    Layout {
        #[command(flatten)]
        area: Area,
    },
    /// Render a custom orthographic view.
    View {
        /// Camera angles in degrees.
        #[arg(long, value_names = ["YAW", "PITCH"], allow_negative_numbers = true)]
        angle: Option<Vec<f32>>,
        #[command(flatten)]
        area: Area,
        /// Display planning volumes, alignment directions and layout conflicts.
        #[arg(long)]
        layout: bool,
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
        /// Reject new conflicts in this root scene before committing the batch.
        #[arg(long, value_name = "KEY")]
        check_in: Option<String>,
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
        /// Refuse to save if the active composition has any layout issues.
        #[arg(long)]
        require_clear: bool,
    },
    /// Close the editor if all documents are clean.
    Close,
    #[command(external_subcommand)]
    Raw(Vec<String>),
}

#[derive(Args)]
#[command(group(ArgGroup::new("target").args(["center","focus"])))]
pub struct Area {
    /// World-space center. Omit center and span to fit the scene.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true, requires = "span", conflicts_with = "focus")]
    center: Option<Vec<f32>>,
    /// Center on a composed entity path.
    #[arg(long, value_name = "PATH", requires = "span")]
    focus: Option<String>,
    /// Orthographic window height in world units.
    #[arg(long, requires = "target")]
    span: Option<f32>,
    /// Clip to this depth around the target. Scoped comparison sheets default to the span.
    #[arg(long, requires = "span")]
    depth: Option<f32>,
}

impl Area {
    fn frame(self) -> Result<(Option<CameraFrame>, Option<String>), String> {
        if self
            .depth
            .is_some_and(|depth| !(0.01..=100000.).contains(&depth))
        {
            return Err("Expected a finite depth between 0.01 and 100000".into());
        }
        let camera = match self.span {
            Some(span) if span.is_finite() => Some(CameraFrame {
                center: self
                    .center
                    .map(coordinates)
                    .transpose()?
                    .unwrap_or_default(),
                span,
                depth: self.depth,
            }),
            Some(_) => return Err("Provide a finite --span".into()),
            None => None,
        };
        Ok((camera, self.focus))
    }
}

#[derive(Clone, Parser)]
#[command(name = "edit", group(
    ArgGroup::new("changes").required(true).multiple(true).args([
        "add_box", "add_capsule", "add_sphere", "remove_box", "remove_capsule", "remove_sphere", "radius", "half_segment", "rename", "translation", "rotation_degrees",
        "scale", "offset", "half_size", "place", "new", "link", "delete", "guide", "relative_to", "move_by",
    ])
))]
pub struct EditArgs {
    /// Local entity ID in the active source.
    id: String,
    /// Place a new linked scene with the given local ID.
    #[arg(long, value_name = "KEY", conflicts_with_all = ["new", "link", "add_box", "add_capsule", "add_sphere", "rename"])]
    place: Option<String>,
    /// Create an empty placement, for example a clearance volume.
    #[arg(long, conflicts_with_all = ["add_box", "add_capsule", "add_sphere", "rename"])]
    new: bool,
    /// Set the scene reference on an existing placement.
    #[arg(long, value_name = "KEY")]
    link: Option<String>,
    /// Remove the local placement and all its components.
    #[arg(long, conflicts_with_all = ["place", "new", "link", "guide", "add_box", "add_capsule", "add_sphere", "rename", "translation", "rotation_degrees", "scale", "offset", "half_size", "remove_box", "remove_capsule", "remove_sphere", "radius", "half_segment"])]
    delete: bool,
    /// Assign an authoring role. Volume scale XYZ gives length, height and width.
    #[arg(long, value_enum)]
    guide: Option<GuideChoice>,
    /// Match related guides by name. Defaults to "default".
    #[arg(long, requires = "guide")]
    group: Option<String>,
    /// Set position and angles relative to this local entity's origin and orientation.
    #[arg(long, value_name = "ID", conflicts_with = "delete")]
    relative_to: Option<String>,
    /// Move from the current position by this world-unit delta.
    #[arg(long, value_names=["X","Y","Z"], allow_negative_numbers=true, conflicts_with_all=["delete","relative_to","translation","new","place"])]
    move_by: Option<Vec<f32>>,
    /// Create a separate box at this entity's transform and edit that new box.
    #[arg(long)]
    add_box: bool,
    /// Create a separate capsule at this entity's transform.
    #[arg(long, conflicts_with = "add_box")]
    add_capsule: bool,
    /// Create a separate sphere at this entity's transform.
    #[arg(long, conflicts_with_all = ["add_box", "add_capsule"])]
    add_sphere: bool,
    /// Remove only the solid box component.
    #[arg(long, conflicts_with_all = ["add_box", "offset", "half_size"])]
    remove_box: bool,
    /// Remove the solid capsule component.
    #[arg(long, conflicts_with_all = ["add_capsule", "radius", "half_segment"])]
    remove_capsule: bool,
    /// Remove the solid sphere component.
    #[arg(long, conflicts_with_all = ["add_sphere", "radius"])]
    remove_sphere: bool,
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
    /// Collider center in entity-local coordinates.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    offset: Option<Vec<f32>>,
    /// Positive box half-extents.
    #[arg(long, value_names = ["X", "Y", "Z"], allow_negative_numbers = true)]
    half_size: Option<Vec<f32>>,
    /// Capsule radius in local units.
    #[arg(long)]
    radius: Option<f32>,
    /// Half the length of the capsule's central segment.
    #[arg(long)]
    half_segment: Option<f32>,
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
            place: self.place,
            new: self.new,
            link: self.link,
            delete: self.delete,
            guide: self.guide,
            group: self.group,
            relative_to: self.relative_to,
            move_by: self.move_by.map(coordinates).transpose()?,
            add_box: self.add_box,
            add_capsule: self.add_capsule,
            add_sphere: self.add_sphere,
            remove_box: self.remove_box,
            remove_capsule: self.remove_capsule,
            remove_sphere: self.remove_sphere,
            rename: self.rename,
            translation: self.translation.map(coordinates).transpose()?,
            rotation_degrees: self.rotation_degrees.map(coordinates).transpose()?,
            scale: self.scale.map(coordinates).transpose()?,
            offset: self.offset.map(coordinates).transpose()?,
            half_size: self.half_size.map(coordinates).transpose()?,
            radius: self.radius,
            half_segment: self.half_segment,
        })
    }
}

pub(super) enum Submission {
    Single(Value),
    Views {
        camera: Option<CameraFrame>,
        focus: Option<String>,
        layout: bool,
    },
}

impl AgentCommand {
    pub(super) fn submission(self) -> Result<Submission, String> {
        let request = match self {
            Self::List { filter } => Request::List { filter },
            Self::Open { key } => Request::Open { key },
            Self::New { key, revision } => Request::New { key, revision },
            Self::Extract { key, ids, revision } => Request::Extract { key, ids, revision },
            Self::Inspect => Request::Inspect,
            Self::Measure { path } => Request::Measure { path },
            Self::Select { path } => Request::Select { path },
            Self::View {
                angle,
                area,
                solids,
                review,
                layout,
            } => {
                let (camera, focus) = area.frame()?;
                Request::View {
                    angle: angle.map(coordinates).transpose()?,
                    camera,
                    focus,
                    solids,
                    review,
                    layout,
                }
            }
            Self::Layout { area } => {
                let (camera, focus) = area.frame()?;
                Request::Layout { camera, focus }
            }
            Self::Edit {
                revision,
                first,
                check_in,
                then,
            } => Request::Edit {
                revision,
                check_in,
                changes: std::iter::once(*first)
                    .chain(then)
                    .map(EditArgs::change)
                    .collect::<Result<_, _>>()?,
            },
            Self::Undo { revision } => Request::Undo { revision },
            Self::Redo { revision } => Request::Redo { revision },
            Self::Validate => Request::Validate,
            Self::Save {
                revision,
                require_clear,
            } => Request::Save {
                revision,
                require_clear,
            },
            Self::Close => Request::Close,
            Self::Views { area, layout } => {
                let (camera, focus) = area.frame()?;
                return Ok(Submission::Views {
                    camera,
                    focus,
                    layout,
                });
            }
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
