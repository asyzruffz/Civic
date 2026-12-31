//! Apply inspector text to a scratch document before shared scene validation.
use crate::document::Result;
use bevy::{ecs::component::Mutable, prelude::*};
use civic_game::{
    InteractionPoint, LayoutGuide, LocalId, Placement, SceneDialogue, SceneLanding, SceneRef,
    Socket, SolidBox, SolidCapsule, SolidSphere, VisualKey,
};

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Id,
    LayoutGroup,
    Translation(usize),
    Rotation(usize),
    Scale(usize),
    Offset(usize),
    Half(usize),
    CapsuleOffset(usize),
    CapsuleRadius,
    CapsuleHalfSegment,
    SphereOffset(usize),
    SphereRadius,
    Visual,
    Link,
    Socket,
    InteractionRange,
    InteractionKey,
    DialogueRange,
    Speaker,
    Message(usize),
    HalfWidth,
    BackZ,
    PlatformFrontZ,
    RampEndZ,
    Height,
}

fn component<'a, T: Component<Mutability = Mutable>>(
    entity: &'a mut EntityWorldMut<'_>,
) -> Result<Mut<'a, T>> {
    entity
        .get_mut::<T>()
        .ok_or_else(|| "Component no longer present".into())
}

impl Field {
    pub(super) fn write(
        self,
        entity: &mut EntityWorldMut,
        value: String,
        selection: &mut String,
    ) -> Result<()> {
        let number = || {
            value
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or_else(|| format!("{self:?} requires a finite number"))
        };
        match self {
            Self::Id => {
                component::<LocalId>(entity)?.0 = value.clone();
                *selection = value;
            }
            Self::Translation(i) => component::<Placement>(entity)?.translation[i] = number()?,
            Self::Rotation(i) => component::<Placement>(entity)?.rotation_degrees[i] = number()?,
            Self::Scale(i) => component::<Placement>(entity)?.scale[i] = number()?,
            Self::Offset(i) => component::<SolidBox>(entity)?.offset[i] = number()?,
            Self::Half(i) => component::<SolidBox>(entity)?.half_size[i] = number()?,
            Self::CapsuleOffset(i) => component::<SolidCapsule>(entity)?.offset[i] = number()?,
            Self::CapsuleRadius => component::<SolidCapsule>(entity)?.radius = number()?,
            Self::CapsuleHalfSegment => component::<SolidCapsule>(entity)?.half_segment = number()?,
            Self::SphereOffset(i) => component::<SolidSphere>(entity)?.offset[i] = number()?,
            Self::SphereRadius => component::<SolidSphere>(entity)?.radius = number()?,
            // Pickers assign an asset when adding a component or changing its source.
            Self::Visual => {
                entity.insert(VisualKey(value));
            }
            Self::Link => {
                entity.insert(SceneRef { key: value });
            }
            Self::LayoutGroup => component::<LayoutGuide>(entity)?.group = value,
            Self::Socket => component::<Socket>(entity)?.kind = value,
            Self::InteractionRange => component::<InteractionPoint>(entity)?.range = number()?,
            Self::InteractionKey => component::<InteractionPoint>(entity)?.dialogue = value,
            Self::DialogueRange => component::<SceneDialogue>(entity)?.range = number()?,
            Self::Speaker => {
                component::<SceneDialogue>(entity)?.speaker =
                    (!value.trim().is_empty()).then_some(value);
            }
            Self::Message(index) => {
                if value.trim().is_empty() {
                    return Err(format!("Message {} cannot be empty", index + 1));
                }
                *component::<SceneDialogue>(entity)?
                    .messages
                    .get_mut(index)
                    .ok_or("Message no longer present")? = value;
            }
            Self::HalfWidth => component::<SceneLanding>(entity)?.half_width = number()?,
            Self::BackZ => component::<SceneLanding>(entity)?.back_z = number()?,
            Self::PlatformFrontZ => component::<SceneLanding>(entity)?.platform_front_z = number()?,
            Self::RampEndZ => component::<SceneLanding>(entity)?.ramp_end_z = number()?,
            Self::Height => component::<SceneLanding>(entity)?.height = number()?,
        }
        Ok(())
    }
}
