use bevy::prelude::*;

// 1. The pure Grid components
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridPos {
    pub x: i32,
    pub y: i32,
}

impl GridPos {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Resource)]
pub struct GridSettings {
    pub tile_size: f32, 
    pub width: i32, 
    pub height: i32, 
}

// 2. The Plugin (Notice we stripped out map loading and player movement!)
pub struct GridPlugin;

impl Plugin for GridPlugin {
    fn build(&self, app: &mut App){
        // The ONLY thing this plugin does now is ensure grid math works.
        app.add_systems(PostUpdate, sync_grid_transforms);
    }
}

// 3. The Math System
pub fn sync_grid_transforms(
    grid: Res<GridSettings>,
    mut query: Query<(&GridPos, &mut Transform), Changed<GridPos>>,
) {
    for (pos, mut transform) in query.iter_mut() {
        transform.translation.x = pos.x as f32 * grid.tile_size;
        transform.translation.y = pos.y as f32 * grid.tile_size;
    }
}