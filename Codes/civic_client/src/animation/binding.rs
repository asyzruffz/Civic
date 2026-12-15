use super::{AnimationRig, BoundRig};
use bevy::{
    animation::{AnimatedBy, AnimationTargetId},
    prelude::*,
};

/// Bind separate animation files to a model without embedded animation data.
/// IDs use paths relative to each imported glTF root, matching Bevy's loader.
pub(super) fn bind_rigs(
    mut commands: Commands,
    rigs: Query<(Entity, &AnimationRig, &Children), Without<BoundRig>>,
    hierarchy: Query<(Option<&Name>, Option<&Children>)>,
) {
    for (entity, rig, children) in &rigs {
        let mut search: Vec<_> = children.iter().collect();
        let mut root = None;
        while let Some(candidate) = search.pop() {
            let Ok((name, children)) = hierarchy.get(candidate) else {
                continue;
            };
            if name.is_some_and(|name| name.as_str() == rig.root_name) {
                root = Some(candidate);
                break;
            }
            if let Some(children) = children {
                search.extend(children.iter());
            }
        }
        let Some(root) = root else { continue };
        let mut pending = vec![(root, Vec::<Name>::new())];
        while let Some((target, mut path)) = pending.pop() {
            let Ok((name, children)) = hierarchy.get(target) else {
                continue;
            };
            if let Some(name) = name {
                path.push(name.clone());
                commands.entity(target).insert((
                    AnimationTargetId::from_names(path.iter()),
                    AnimatedBy(entity),
                ));
            }
            if let Some(children) = children {
                pending.extend(children.iter().map(|child| (child, path.clone())));
            }
        }
        commands.entity(entity).insert((
            BoundRig,
            AnimationPlayer::default(),
            AnimationGraphHandle(rig.graph.clone()),
            AnimationTransitions::new(),
        ));
    }
}
