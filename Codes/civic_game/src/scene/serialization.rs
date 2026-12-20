//! The same type list controls registration, extraction and loading.
use super::definition::*;
use bevy::{
    ecs::entity::EntityHashMap,
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldBuilder, WorldFilter},
};
use std::collections::HashSet;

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
}

pub(super) struct Item {
    pub file_id: Entity,
    pub id: String,
    pub placement: Placement,
    pub reference: Option<String>,
    pub solid: Option<SolidBox>,
    pub arrival: bool,
}

impl SceneSchema {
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
        app.register_type::<SceneKind>();
        include_types!(
            SceneInfo,
            LocalId,
            Placement,
            SceneRef,
            SolidBox,
            VisualKey,
            Socket,
            InteractionPoint,
            PlayerSpawn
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
        let ids: Vec<_> = entities.into_iter().collect();
        if let Some(id) = ids.iter().find(|id| world.get_entity(**id).is_err()) {
            return Err(SceneError::new("document", format!("missing entity {id}")));
        }
        let mut scene = DynamicWorldBuilder::from_world(world, &self.registry.read())
            .deny_all()
            .with_component_filter(self.allowed.clone())
            .extract_entities(ids.into_iter())
            .remove_empty_entities()
            .build();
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
                if info.is_some() || entry.components.len() != 1 {
                    return Err(SceneError::new(path, "expected one standalone SceneInfo"));
                }
                if metadata.version != SCENE_VERSION || !valid_key(&metadata.key) {
                    return Err(SceneError::new(
                        path,
                        format!("invalid key or unsupported version in {metadata:?}"),
                    ));
                }
                if let SceneKind::District { half_size } = metadata.kind
                    && (!half_size.is_finite() || half_size.min_element() <= 0.0)
                {
                    return Err(SceneError::new(path, "invalid district half_size"));
                }
                info = Some(metadata.clone());
            } else {
                items.push(Item::read(entity, entry.entity, path)?);
            }
        }
        let info = info.ok_or_else(|| SceneError::new(path, "missing SceneInfo"))?;
        items.sort_by(|a, b| a.id.cmp(&b.id));
        if let Some(pair) = items.windows(2).find(|pair| pair[0].id == pair[1].id) {
            return Err(SceneError::new(
                path,
                format!("duplicate LocalId {}", pair[0].id),
            ));
        }
        let arrivals = items.iter().filter(|item| item.arrival).count();
        if arrivals != usize::from(matches!(info.kind, SceneKind::District { .. })) {
            return Err(SceneError::new(
                path,
                "districts require one PlayerSpawn, micro scenes require zero",
            ));
        }
        Ok(Document { info, items })
    }
}

impl Item {
    fn read(entity: EntityRef, file_id: Entity, path: &str) -> Result<Self, SceneError> {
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
        let solid = entity.get::<SolidBox>().copied();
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
            arrival: entity.contains::<PlayerSpawn>(),
        })
    }
}
