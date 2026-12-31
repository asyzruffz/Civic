use super::View;
use crate::document::Library;
use bevy::prelude::*;
use civic_game::{
    OcclusionBounds, Placement, SceneLanding, SceneRef, SolidBox, SolidCapsule, SolidSphere,
    VisualKey, compile_scene_graph,
};
use std::{collections::HashMap, collections::HashSet};

#[derive(Component)]
pub struct Preview {
    pub(crate) path: String,
    original: Placement,
}

#[derive(Component)]
pub struct PreviewRoot;

fn attach_visual_data(obj: &mut EntityCommands, source: EntityRef) {
    if let Some(key) = source.get::<VisualKey>() {
        obj.insert(key.clone());
    }
    if let Some(shape) = source.get::<SolidBox>() {
        obj.insert(*shape);
    }
    if let Some(shape) = source.get::<SolidCapsule>() {
        obj.insert(*shape);
    }
    if let Some(shape) = source.get::<SolidSphere>() {
        obj.insert(*shape);
    }
    if let Some(bounds) = source.get::<OcclusionBounds>() {
        obj.insert(*bounds);
    }
    if let Some(landing) = source.get::<SceneLanding>() {
        obj.insert(*landing);
    }
}

pub fn sync(
    mut commands: Commands,
    library: Res<Library>,
    mut last: Local<(u64, bool)>,
    mut objects: Query<(Entity, &Preview, &mut Transform)>,
    roots: Query<Entity, With<PreviewRoot>>,
    view: Res<View>,
) {
    let show_generated = (view.layout || view.review)
        && library.generator.owner == library.active
        && library.generator.preview.is_empty()
        && !library.active.is_empty();
    if *last != (library.content_revision, show_generated) {
        *last = (library.content_revision, show_generated);
        for root in &roots {
            commands.entity(root).despawn();
        }
        let Some(active) = library.active() else {
            return;
        };
        let root = commands
            .spawn((PreviewRoot, Transform::default(), Visibility::default()))
            .id();
        // Reproduce the local hierarchy instead of decomposing a sheared world matrix.
        let mut ids = HashMap::new();
        for item in &library.members {
            let source = library.entity(item);
            let original = *source.get::<Placement>().unwrap();
            let mut obj = commands.spawn((
                original.transform(),
                Visibility::default(),
                Preview {
                    path: item.path.clone(),
                    original,
                },
            ));
            attach_visual_data(&mut obj, source);
            let parent = item
                .path
                .rsplit_once('/')
                .map_or(root, |(path, _)| ids[path]);
            obj.insert(ChildOf(parent));
            ids.insert(item.path.clone(), obj.id());
        }
        // Linked scenes may contain generators of their own. Show those children
        // even when the active scene's generator is not being previewed.
        for link in library
            .members
            .iter()
            .filter(|member| !member.path.contains('/'))
        {
            let Some(reference) = library.entity(link).get::<SceneRef>() else {
                continue;
            };
            let Some(file) = library.files.get(&reference.key) else {
                continue;
            };
            let lookup = |key: &str| library.files.get(key).map(|file| &file.doc);
            let Ok(compiled) = compile_scene_graph(&file.doc, lookup) else {
                continue;
            };
            let Ok(members) = file.doc.compose_generated(lookup, &compiled.results) else {
                continue;
            };
            let mut generated_paths = HashSet::new();
            for item in members {
                let path = format!("{}/{}", link.path, item.path);
                let (parent_path, _) = path.rsplit_once('/').unwrap();
                let generated_parent = generated_paths.contains(parent_path);
                if item.source.is_some() && !generated_parent {
                    continue;
                }
                let mut obj = commands.spawn((item.placement.transform(), Visibility::default()));
                if !generated_parent {
                    obj.insert(GeneratedPreview);
                }
                if let Some((source, entity)) = &item.source {
                    let source = library.files[source].doc.world.entity(*entity);
                    attach_visual_data(&mut obj, source);
                }
                obj.insert(ChildOf(ids[parent_path]));
                let id = obj.id();
                generated_paths.insert(path.clone());
                ids.insert(path, id);
            }
        }
        if library.generator.owner == library.active {
            let lookup = |key: &str| library.files.get(key).map(|file| &file.doc);
            let compiled = show_generated
                .then(|| compile_scene_graph(&active.doc, lookup).ok())
                .flatten();
            let graph = compiled
                .as_ref()
                .map_or(&library.generator.preview_graph, |c| &c.results);
            let placements = compiled
                .as_ref()
                .and_then(|c| c.results.get(&library.active))
                .map_or(&library.generator.preview, |r| &r.placements);
            for placement in placements {
                let Some(file) = library.files.get(&placement.key) else {
                    continue;
                };
                let Ok(members) = file.doc.compose_generated(lookup, graph) else {
                    continue;
                };
                let root = commands
                    .spawn((
                        GeneratedPreview,
                        ChildOf(root),
                        placement.placement.transform(),
                        Visibility::default(),
                    ))
                    .id();
                let mut ids = HashMap::new();
                for item in &members {
                    let mut obj =
                        commands.spawn((item.placement.transform(), Visibility::default()));
                    if let Some((source, entity)) = &item.source {
                        let source = library.files[source].doc.world.entity(*entity);
                        attach_visual_data(&mut obj, source);
                    }
                    let parent = item
                        .path
                        .rsplit_once('/')
                        .map_or(root, |(parent, _)| ids[parent]);
                    obj.insert(ChildOf(parent));
                    ids.insert(item.path.as_str(), obj.id());
                }
            }
        }
    } else if view.is_changed() {
        for (_, obj, mut transform) in &mut objects {
            let next = view.local(&obj.path, obj.original).transform();
            if *transform != next {
                *transform = next;
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct GeneratedPreview;
