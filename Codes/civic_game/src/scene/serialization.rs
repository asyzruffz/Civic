//! The same type list controls registration, extraction and loading.
use super::{definition::*, generation::SceneGenerator, instance::GeneratedSceneInstance};
use bevy::{
    ecs::entity::EntityHashMap,
    prelude::*,
    world_serialization::serde::WorldDeserializer,
    world_serialization::{DynamicWorld, DynamicWorldBuilder, WorldFilter},
};
use ron::de::Deserializer as RonDeserializer;
use serde::de::DeserializeSeed;
use std::{collections::HashSet, iter};

/// Editable authored entities, isolated from the running world and its descendants.
pub struct SceneDocument {
    pub world: World,
    pub metadata: Entity,
    pub entities: Vec<Entity>,
}

impl SceneDocument {
    pub fn info(&self) -> &SceneInfo {
        self.world
            .get::<SceneInfo>(self.metadata)
            .expect("document metadata")
    }

    pub fn serialize(&self, schema: &SceneSchema) -> Result<String, SceneError> {
        schema.serialize(
            &self.world,
            iter::once(self.metadata).chain(self.entities.iter().copied()),
        )
    }
}

#[derive(Resource)]
pub struct SceneSchema {
    registry: AppTypeRegistry,
    allowed: WorldFilter,
}

/// Preserves the original file key when extracting a previously loaded document.
#[derive(Component)]
pub(super) struct FileEntity(pub Entity);

pub(super) struct Document {
    pub info: SceneInfo,
    pub items: Vec<Item>,
    pub generator: bool,
}

pub(super) struct Item {
    pub file_id: Entity,
    pub id: String,
    pub placement: Placement,
    pub reference: Option<String>,
    pub solid: Option<SolidBox>,
    pub capsule: Option<SolidCapsule>,
    pub sphere: Option<SolidSphere>,
}

impl SceneSchema {
    /// Parse a single document from disk or an undo snapshot using Bevy's world format.
    pub fn deserialize(
        &self,
        mut server: &AssetServer,
        text: &str,
        path: &str,
    ) -> Result<SceneDocument, SceneError> {
        let mut reader =
            RonDeserializer::from_str(text).map_err(|e| SceneError::new(path, e.to_string()))?;
        let scene = WorldDeserializer {
            type_registry: &self.registry.read(),
            load_from_path: &mut server,
        }
        .deserialize(&mut reader)
        .map_err(|e| SceneError::new(path, reader.span_error(e).to_string()))?;
        reader
            .end()
            .map_err(|e| SceneError::new(path, reader.span_error(e).to_string()))?;
        let (_, document) = self.read(&scene, path)?;
        Ok(document)
    }

    pub(super) fn register(app: &mut App) -> Self {
        let mut allowed = WorldFilter::deny_all();
        macro_rules! include_types {
            ($($ty:ty),*) => {
                $(
                    app.register_type::<$ty>();
                    allowed = allowed.allow::<$ty>();
                )*
            }
        }
        include_types!(
            SceneInfo,
            LocalId,
            Placement,
            SceneRef,
            LayoutGuide,
            SolidBox,
            SolidCapsule,
            SolidSphere,
            OcclusionBounds,
            Doorway,
            VisualKey,
            Socket,
            InteractionPoint,
            PlayerSpawn,
            SceneDialogue,
            SceneLanding,
            SceneGenerator
        );
        Self {
            registry: app.world().resource::<AppTypeRegistry>().clone(),
            allowed,
        }
    }

    /// Extract one document, passing its metadata and direct authored entities.
    /// Only authored components of the given entities are extracted. Child
    /// scenes remain references because extraction never follows the hierarchy.
    pub fn serialize(
        &self,
        world: &World,
        entities: impl IntoIterator<Item = Entity>,
    ) -> Result<String, SceneError> {
        let ids: Vec<_> = entities
            .into_iter()
            .filter(|id| world.get::<GeneratedSceneInstance>(*id).is_none())
            .collect();
        if let Some(id) = ids.iter().find(|id| world.get_entity(**id).is_err()) {
            return Err(SceneError::new("document", format!("missing entity {id}")));
        }
        let mut scene = DynamicWorldBuilder::from_world(world, &self.registry.read())
            .deny_all()
            .with_component_filter(self.allowed.clone())
            .extract_entities(ids.into_iter())
            .remove_empty_entities()
            .build();
        for entity in &mut scene.entities {
            entity.components.sort_by_key(|component| {
                component
                    .get_represented_type_info()
                    .map(|info| info.type_path())
            });
        }
        // Keep existing file keys through edits. Allocate keys for new records
        // independently of the ECS allocation order in the editor or game.
        let reserved: HashSet<_> = scene
            .entities
            .iter()
            .filter_map(|e| world.get::<FileEntity>(e.entity).map(|id| id.0))
            .collect();
        let mut available = (0..u32::MAX)
            .filter_map(Entity::from_raw_u32)
            .filter(|key| !reserved.contains(key));
        scene
            .entities
            .sort_by_key(|e| world.get::<LocalId>(e.entity).map(|id| &id.0));
        for entry in &mut scene.entities {
            entry.entity = match world.get::<FileEntity>(entry.entity) {
                Some(original) => original.0,
                None => available
                    .next()
                    .ok_or_else(|| SceneError::new("document", "no file keys available"))?,
            };
        }
        scene.entities.sort_by_key(|e| e.entity.to_bits());
        self.inspect(&scene, "document")?;
        scene
            .serialize(&self.registry.read())
            .map_err(|e| SceneError::new("document", e.to_string()))
    }

    /// Check the allowlist before any reflected write, including the isolated
    /// scratch world used to validate typed fields.
    pub(super) fn inspect(&self, scene: &DynamicWorld, path: &str) -> Result<Document, SceneError> {
        self.read(scene, path).map(|(definition, _)| definition)
    }

    pub(super) fn read(
        &self,
        scene: &DynamicWorld,
        path: &str,
    ) -> Result<(Document, SceneDocument), SceneError> {
        if !scene.resources.is_empty() {
            return Err(SceneError::new(path, "scene resources must be empty"));
        }
        let mut keys = HashSet::new();
        for entry in &scene.entities {
            if !keys.insert(entry.entity) {
                return Err(SceneError::new(path, "duplicate numeric file key"));
            }
            let mut types = HashSet::new();
            for component in &entry.components {
                let ty = component
                    .get_represented_type_info()
                    .ok_or_else(|| SceneError::new(path, "missing component type"))?;
                if !self.allowed.is_allowed_by_id(ty.type_id()) || !types.insert(ty.type_id()) {
                    return Err(SceneError::new(
                        path,
                        format!("unexpected component {}", ty.type_path()),
                    ));
                }
            }
        }

        let mut scratch = World::new();
        let mut map = EntityHashMap::default();
        scene
            .write_to_world_with(&mut scratch, &mut map, &self.registry.read())
            .map_err(|e| SceneError::new(path, e.to_string()))?;
        let mut info = None;
        let mut items = Vec::new();
        for entry in &scene.entities {
            let entity = scratch.entity(map[&entry.entity]);
            if let Some(metadata) = entity.get::<SceneInfo>() {
                if info.is_some()
                    || entry.components.len()
                        != 1 + usize::from(entity.contains::<SceneGenerator>())
                {
                    return Err(SceneError::new(path, "expected one standalone SceneInfo"));
                }
                if metadata.version != SCENE_VERSION || !valid_key(&metadata.key) {
                    return Err(SceneError::new(
                        path,
                        format!("invalid key or unsupported version in {metadata:?}"),
                    ));
                }
                info = Some((metadata.clone(), entity.id()));
            } else {
                items.push(Item::read(entity, entry.entity, path)?);
            }
        }
        let (info, metadata) = info.ok_or_else(|| SceneError::new(path, "missing SceneInfo"))?;
        items.sort_by(|a, b| a.id.cmp(&b.id));
        if let Some(pair) = items.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(SceneError::new(
                path,
                format!("duplicate LocalId {}", pair[0].id),
            ));
        }
        if let Some(generator) = scratch.get::<SceneGenerator>(metadata) {
            let mut pitch_ids = HashSet::new();
            let mut candidates = HashSet::new();
            for candidate in &generator.candidates {
                if !valid_key(&candidate.key)
                    || candidate.weight == 0
                    || !candidates.insert(&candidate.key)
                {
                    return Err(SceneError::new(
                        path,
                        "invalid or duplicate generator candidate",
                    ));
                }
            }
            for pitch in &generator.pitches {
                if !valid_key(&pitch.id)
                    || !pitch_ids.insert(&pitch.id)
                    || !items.iter().any(|item| {
                        item.id == pitch.id
                            && item.reference.is_none()
                            && item.solid.is_none()
                            && item.capsule.is_none()
                            && item.sphere.is_none()
                    })
                    || pitch
                        .pinned
                        .as_ref()
                        .is_some_and(|key| !candidates.contains(key))
                {
                    return Err(SceneError::new(
                        path,
                        format!("invalid generator pitch {}", pitch.id),
                    ));
                }
                if pitch.enabled
                    && items
                        .iter()
                        .any(|item| item.id == format!("generated-{}", pitch.id))
                {
                    return Err(SceneError::new(
                        path,
                        format!("generated slot for {} already exists", pitch.id),
                    ));
                }
            }
        }
        let generator = scratch.get::<SceneGenerator>(metadata).is_some();
        let entities = items.iter().map(|item| map[&item.file_id]).collect();
        for (key, entity) in map {
            scratch.entity_mut(entity).insert(FileEntity(key));
        }
        Ok((
            Document {
                info,
                items,
                generator,
            },
            SceneDocument {
                world: scratch,
                metadata,
                entities,
            },
        ))
    }
}

impl Item {
    fn read(entity: EntityRef, file_id: Entity, path: &str) -> Result<Self, SceneError> {
        if entity.contains::<SceneGenerator>() {
            return Err(SceneError::new(path, "generator must be on scene metadata"));
        }
        let id = &entity
            .get::<LocalId>()
            .ok_or_else(|| SceneError::new(path, format!("missing LocalId on {file_id}")))?
            .0;
        let error = |reason| SceneError::new(format!("{path}/{id}"), reason);
        if !valid_key(id) {
            return Err(error("invalid LocalId"));
        }
        let placement = *entity
            .get::<Placement>()
            .filter(|p| p.valid())
            .ok_or_else(|| error("missing or invalid Placement"))?;
        if entity
            .get::<Doorway>()
            .is_some_and(|door| !valid_key(&door.pair) || door.name.trim().is_empty())
        {
            return Err(error("invalid doorway pair or name"));
        }
        if entity.get::<OcclusionBounds>().is_some_and(|b| {
            !b.offset.is_finite() || !b.half_size.is_finite() || b.half_size.min_element() <= 0.
        }) {
            return Err(error("invalid occlusion bounds"));
        }
        if entity
            .get::<LayoutGuide>()
            .is_some_and(|guide| !valid_key(&guide.group))
        {
            return Err(error("invalid layout group"));
        }
        let solid = entity.get::<SolidBox>().copied();
        let capsule = entity.get::<SolidCapsule>().copied();
        let sphere = entity.get::<SolidSphere>().copied();
        if sphere.is_some_and(|v| !v.offset.is_finite() || !v.radius.is_finite() || v.radius <= 0.)
            || usize::from(solid.is_some())
                + usize::from(capsule.is_some())
                + usize::from(sphere.is_some())
                > 1
        {
            return Err(error("invalid SolidSphere or multiple solid shapes"));
        }
        if capsule.is_some_and(|v| {
            !v.offset.is_finite()
                || !v.radius.is_finite()
                || v.radius <= 0.
                || !v.half_segment.is_finite()
                || v.half_segment < 0.
        }) || (solid.is_some() && capsule.is_some())
        {
            return Err(error("invalid SolidCapsule or multiple solid shapes"));
        }
        if let Some(shape) = solid
            && (!shape.offset.is_finite()
                || !shape.half_size.is_finite()
                || shape.half_size.min_element() <= 0.0)
        {
            return Err(error("invalid SolidBox offset or half_size"));
        }
        if entity
            .get::<InteractionPoint>()
            .is_some_and(|i| !i.range.is_finite() || i.range <= 0.0 || !valid_key(&i.dialogue))
        {
            return Err(error("invalid interaction range or dialogue key"));
        }
        if entity.get::<SceneDialogue>().is_some_and(|v| {
            !v.range.is_finite()
                || v.range <= 0.
                || v.messages.is_empty()
                || v.messages.iter().any(|m| m.trim().is_empty())
        }) {
            return Err(error("invalid dialogue"));
        }
        if entity.get::<SceneLanding>().is_some_and(|v| {
            !v.half_width.is_finite()
                || !v.back_z.is_finite()
                || !v.platform_front_z.is_finite()
                || !v.ramp_end_z.is_finite()
                || !v.height.is_finite()
                || v.half_width <= 0.
                || v.height <= 0.
                || v.back_z >= v.platform_front_z
                || v.platform_front_z >= v.ramp_end_z
        }) {
            return Err(error("invalid landing"));
        }
        let reference = entity.get::<SceneRef>().map(|r| r.key.clone());
        if reference.as_deref().is_some_and(|key| !valid_key(key))
            || entity.get::<Socket>().is_some_and(|s| !valid_key(&s.kind))
            || entity.get::<VisualKey>().is_some_and(|v| !valid_key(&v.0))
        {
            return Err(error("invalid scene, socket or visual key"));
        }
        Ok(Self {
            file_id,
            id: id.clone(),
            placement,
            reference,
            solid,
            capsule,
            sphere,
        })
    }
}
