use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileType {
    Empty,
    Wall,
    Hazard,
    Enemy, 
    Player,
    Turret,
}

#[derive(Resource)]
pub struct GameMap {
    pub width: i32,
    pub height: i32,
    pub tiles: Vec<TileType>, 
}

impl GameMap {
    pub fn get_tile(&self, x: i32, y: i32) -> TileType {
        // If the coordinate is outside the map boundaries, treat it as a Wall
        if x < 0 || x >= self.width || y < 0 || y >= self.height {
            return TileType::Wall; 
        }
        
        let index = (y * self.width) + x;
        self.tiles[index as usize]
    }
}

pub fn parse_text_map(map_text: &str) -> (i32, i32, Vec<TileType>) {
    let mut tiles = Vec::new();
    
    let lines: Vec<&str> = map_text.trim().lines().collect();
    let height = lines.len() as i32;
    let width = if height > 0 { lines[0].trim().len() as i32 } else { 0 };

    for line in lines.iter().rev() {
        for char in line.trim().chars() {
            let tile = match char {
                '.' => TileType::Empty,
                '#' => TileType::Wall,
                '~' => TileType::Hazard,
                'E' => TileType::Enemy,
                'P' => TileType::Player,
                'T' => TileType::Turret,
                _ => TileType::Empty, 
            };
            tiles.push(tile);
        }
    }

    (width, height, tiles)
}