//! Repeatable, experiment-owned scenarios selectable from the lab shell.

use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScenarioTarget {
    SpatialRenderer,
    PhysicsCourse,
}

#[cfg(feature = "physics-rapier")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScenarioId {
    SpatialBaseline,
    SpatialObstacleCourse,
    SpatialChunkBoundary,
    SpatialSharedMeshes,
    SpatialUniqueMeshes,
    PhysicsBaseline,
    PhysicsBodyLoad64,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct ScenarioDefinition {
    #[cfg(feature = "physics-rapier")]
    pub(crate) id: ScenarioId,
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    target: ScenarioTarget,
}

impl ScenarioDefinition {
    #[cfg(feature = "physics-rapier")]
    const fn new(
        target: ScenarioTarget,
        id: ScenarioId,
        name: &'static str,
        description: &'static str,
    ) -> Self {
        Self {
            id,
            name,
            description,
            target,
        }
    }
}

#[derive(Resource, Default)]
pub(crate) struct ScenarioRegistry {
    definitions: Vec<ScenarioDefinition>,
    spatial_index: usize,
    physics_index: usize,
}

impl ScenarioRegistry {
    #[cfg(feature = "physics-rapier")]
    pub(crate) fn register(&mut self, definition: ScenarioDefinition) {
        if !self
            .definitions
            .iter()
            .any(|registered| registered.id == definition.id)
        {
            self.definitions.push(definition);
        }
    }

    pub(crate) fn selected(&self, target: ScenarioTarget) -> Option<ScenarioDefinition> {
        let index = self.selected_index(target);
        self.definitions
            .iter()
            .filter(|definition| definition.target == target)
            .nth(index)
            .copied()
    }

    #[cfg(feature = "physics-rapier")]
    pub(crate) fn selected_id(&self, target: ScenarioTarget) -> Option<ScenarioId> {
        self.selected(target).map(|scenario| scenario.id)
    }

    pub(crate) fn count(&self, target: ScenarioTarget) -> usize {
        self.definitions
            .iter()
            .filter(|definition| definition.target == target)
            .count()
    }

    pub(crate) fn cycle(&mut self, target: ScenarioTarget) {
        let count = self.count(target);
        if count < 2 {
            return;
        }

        let index = match target {
            ScenarioTarget::SpatialRenderer => &mut self.spatial_index,
            ScenarioTarget::PhysicsCourse => &mut self.physics_index,
        };
        *index = (*index + 1) % count;
    }

    fn selected_index(&self, target: ScenarioTarget) -> usize {
        match target {
            ScenarioTarget::SpatialRenderer => self.spatial_index,
            ScenarioTarget::PhysicsCourse => self.physics_index,
        }
    }
}

#[cfg(feature = "physics-rapier")]
pub(crate) fn register_spatial_scenarios(mut registry: ResMut<ScenarioRegistry>) {
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::SpatialRenderer,
        ScenarioId::SpatialBaseline,
        "Spatial baseline",
        "Default starting position and scene workload.",
    ));
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::SpatialRenderer,
        ScenarioId::SpatialObstacleCourse,
        "Obstacle approach",
        "Starts beside the table footprint for collision and controller checks.",
    ));
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::SpatialRenderer,
        ScenarioId::SpatialChunkBoundary,
        "Chunk-boundary traversal",
        "Starts one metre before the east terrain-window boundary.",
    ));
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::SpatialRenderer,
        ScenarioId::SpatialSharedMeshes,
        "Shared-mesh prop load",
        "Renders 48 repeated static props using one shared mesh asset and one material.",
    ));
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::SpatialRenderer,
        ScenarioId::SpatialUniqueMeshes,
        "Unique-mesh prop load",
        "Renders the same 48 static props with independent but identical mesh assets.",
    ));
}

#[cfg(feature = "physics-rapier")]
pub(crate) fn register_physics_scenarios(mut registry: ResMut<ScenarioRegistry>) {
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::PhysicsCourse,
        ScenarioId::PhysicsBaseline,
        "Physics baseline",
        "Default course with ramps, steps, character, and motion probe.",
    ));
    registry.register(ScenarioDefinition::new(
        ScenarioTarget::PhysicsCourse,
        ScenarioId::PhysicsBodyLoad64,
        "64-body load",
        "Starts with 64 deterministic randomized rigid bodies.",
    ));
}
