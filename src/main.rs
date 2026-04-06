use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::render::RenderPlugin;
use bevy::prelude::*;
use bevy::camera::ScalingMode;
mod grid; 
use grid::*;

mod map; // Your new map logic!
use map::*;
use rand::Rng; // Import the random generator trait
use std::time::Duration;

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum AppState {
    #[default]
    InGame,
    GameOver,
}

#[derive(Event)]
pub struct PlayerHitEvent {}

#[derive(Resource)]
pub struct Score {
    pub value: f32, // Using a float so we can increment it smoothly with delta time
}

pub struct HighScore {
    pub value: f32, // Using a float so we can increment it smoothly with delta time
}

#[derive(Component)]
pub struct ScoreText; // Marker component for the UI

pub fn increment_score(time: Res<Time>, mut score: ResMut<Score>) {
    
    score.value += 10.0 * time.delta_secs(); 
}

pub fn update_score_ui(
    score: Res<Score>,
    mut query: Query<&mut Text, With<ScoreText>>,
) {
    for mut text in query.iter_mut() {
        // In Bevy 0.18, we can just grab the .0 index of the Text tuple struct 
        // to directly overwrite the underlying String!
        text.0 = format!("Score: {}", score.value as u32);
    }
}

pub fn trigger_game_over(
    // We listen to the Trigger directly
    _trigger: On<PlayerHitEvent>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    // Flip the switch! This automatically stops `InGame` systems from running.
    next_state.set(AppState::GameOver);
}

#[derive(Component)]
pub struct RestartButton;

#[derive(Component)]
pub struct GameOverUI;


pub fn cleanup_game_over_ui(
    mut commands: Commands,
    ui_query: Query<Entity, With<GameOverUI>>,
    mut bullets: Query<Entity, With<Projectile>>
) {
    // Because we tagged the root node, despawning it also destroys all the text and buttons inside it!
    for entity in ui_query.iter() {
        commands.entity(entity).despawn();
    }

    for bullet in bullets.iter_mut() {
        commands.entity(bullet).despawn();
    }
}

pub fn restart_button_system(
    // We query for the Interaction state and the BackgroundColor so we can visually highlight it
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<RestartButton>),
    >,
    mut next_state: ResMut<NextState<AppState>>,
    mut score: ResMut<Score>,
) {
    for (interaction, mut color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.2, 0.6, 0.2)); // Turn green on click
                
                score.value = 0.0; // Reset the score
                next_state.set(AppState::InGame); // Change the state!
            }
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4)); // Lighten on hover
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.2, 0.2, 0.2)); // Default color
            }
        }
    }
}

pub fn spawn_game_over_ui(
    mut commands: Commands,
    score: Res<Score>,
) {
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,         
            flex_direction: FlexDirection::Column,   
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)), 
        GameOverUI, // <--- Tag the root node so we can delete it later!
    ))
    .with_children(|parent| {
        parent.spawn((
            Text::new("GAME OVER"),
            TextFont { font_size: 80.0, ..default() },
            TextColor(Color::srgb(1.0, 0.2, 0.2)), 
        ));
        
        parent.spawn((
            Text::new(format!("Final Score: {}", score.value as u32)),
            TextFont { font_size: 30.0, ..default() },
            TextColor(Color::WHITE),
        ));

        // --- NEW: THE RESTART BUTTON ---
        parent.spawn((
            Button, // This tells Bevy to track clicks and hovers!
            Node {
                width: Val::Px(150.0),
                height: Val::Px(50.0),
                margin: UiRect::top(Val::Px(30.0)), // Add some spacing above the button
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.2, 0.2, 0.2)), // Dark gray
            RestartButton, // Tag it so our click system finds it
        )).with_children(|button| {
            button.spawn((
                Text::new("Restart"),
                TextFont { font_size: 25.0, ..default() },
                TextColor(Color::WHITE),
            ));
        });
    });
}



#[derive(Component)]
pub struct Turret{
    pub direction: Vec2,
    
}

#[derive(Component)]
pub struct Projectile{
    pub movement: Vec2,
    pub speed: f32,
}

#[derive(Component)]
pub struct ActionCooldown {
    pub timer: Timer,
}

fn fire_turret(
    time: Res<Time>,
    mut commands: Commands,
    mut turrets: Query<(&mut Turret,&mut ActionCooldown, &GridPos)>,
    grid: Res<GridSettings>,
    asset_server: Res<AssetServer>,
){
    let mut rng = rand::thread_rng();

    for (turret, mut action_timer, pos) in turrets.iter_mut() {
        action_timer.timer.tick(time.delta());
        
        if action_timer.timer.just_finished() {

            // center of turet postion
            let spawn_x = (pos.x as f32 + turret.direction.x) * grid.tile_size;
            let spawn_y = (pos.y as f32 + turret.direction.y) * grid.tile_size;
            // Spawn a Projectile
            commands.spawn((
                Sprite {
                    image: asset_server.load("sprites/Pollen.png"),
                    custom_size: Some(Vec2::splat(0.8)), // Smaller than a normal tile
                    ..default()
                },
                Transform::from_xyz(spawn_x, spawn_y, 0.0),
                Projectile {
                    movement: turret.direction, // Inherit the smart direction!
                    speed: 5.5,
                }
            ));
            let new_cooldown = rng.gen_range(10.0..=14.5);

            // 3. Apply the new duration to the timer!
            action_timer.timer.set_duration(Duration::from_secs_f32(new_cooldown));
        }
    }
}

pub fn move_projectiles_smooth(
    time: Res<Time>,
    mut commands: Commands,
    player_query: Query<&GridPos, With<Player>>,
    map: Res<GameMap>,
    grid: Res<GridSettings>,
  
    mut projectiles: Query<(Entity, &mut Projectile, &mut Transform)>,
) {
    let player_pos = player_query.single().ok();
    for (entity, proj, mut transform) in projectiles.iter_mut() {
        
        // 1. Calculate the continuous movement using delta time!
        let movement = proj.movement * proj.speed * time.delta_secs();
        
        // 2. Apply it to the floating-point Transform
        transform.translation.x += movement.x;
        transform.translation.y += movement.y;

        // 3. Collision Math: Convert the pixel location back into a Grid coordinate
        let grid_x = (transform.translation.x / grid.tile_size).round() as i32;
        let grid_y = (transform.translation.y / grid.tile_size).round() as i32;

        // 4. Check the GameMap array
        if map.get_tile(grid_x, grid_y) == TileType::Wall {
            commands.entity(entity).despawn(); 
        }
        if let Some(p_pos) = player_pos {
            if p_pos.x == grid_x && p_pos.y == grid_y {
                
                
                commands.trigger(PlayerHitEvent {} );
                
                commands.entity(entity).despawn();
            }
        }
    }
}


#[derive(Component)]
pub struct Player;









#[derive(Component)]
pub struct MoveCooldown {
    pub timer: Timer,
}

impl MoveCooldown {
    pub fn new(seconds: f32) -> Self {
        Self {
            // A repeating timer will automatically loop, which gives us our "flat rate"
            timer: Timer::from_seconds(seconds, TimerMode::Repeating),
        }
    }
}




fn main() {
    // 1. Read and parse the map BEFORE the app starts
    let raw_map_string = include_str!("map.txt");
    let (width, height, map_data) = parse_text_map(raw_map_string);

    App::new()
        .add_plugins(DefaultPlugins.set(RenderPlugin {
            render_creation: RenderCreation::Automatic(WgpuSettings {
                backends: Some(Backends::VULKAN),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(GridPlugin)
        .init_state::<AppState>()
        .add_observer(trigger_game_over)
        
        // 2. Insert the Grid and Map Resources
        .insert_resource(GridSettings { 
            tile_size: 1.0, 
            width,
            height,
        })     
        .insert_resource(GameMap {
            width,
            height,
            tiles: map_data,
        })
        
        .insert_resource(Score { value: 0.0})
       
        .add_systems(OnExit(AppState::GameOver), cleanup_game_over_ui)
        .add_systems(Update, restart_button_system.run_if(in_state(AppState::GameOver)))
        .add_systems(Startup, setup)
        .add_systems(Update, (
            player_movement, 
            fire_turret, 
            move_projectiles_smooth,
            increment_score,
            update_score_ui,
        ).run_if(in_state(AppState::InGame)))
        .add_systems(OnEnter(AppState::GameOver), spawn_game_over_ui)
        .run();
}


fn setup(

    mut commands: Commands,
    asset_server: Res<AssetServer>,
    grid: Res<GridSettings>,

    mut map: ResMut<GameMap>,
){
   let mut rng = rand::thread_rng();

    let mut projection = OrthographicProjection::default_2d();

  projection.scaling_mode = ScalingMode::AutoMin { 
        min_width: grid.width as f32, 
        min_height: grid.height as f32 
    };

    commands.spawn((
            Camera2d,
            Projection::Orthographic(projection),
            Transform::from_xyz(
            (grid.width as f32 - 1.0) / 2.0, 
            (grid.height as f32 - 1.0) / 2.0, 
            0.0
        ),
        ));

for x in 0..grid.width {
        for y in 0..grid.height {
            let tile_type = map.get_tile(x, y);

            match tile_type {
                TileType::Empty => {
                    // Spawn Floor
                    commands.spawn((
                        Sprite {
                            color: Color::srgba(0.5, 0.5, 0.5, 0.2), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        Transform::from_xyz(0.0, 0.0, -1.0),
                    ));
                }
                TileType::Wall => {
                    // Spawn Wall
                    commands.spawn((
                        Sprite {
                            color: Color::srgb(0.1, 0.1, 0.1), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        Transform::from_xyz(0.0, 0.0, -0.5),
                    ));
                }
                TileType::Hazard => {
                    // Spawn Hazard (e.g., Orange Lava)
                    commands.spawn((
                        Sprite {
                            color: Color::srgb(0.9, 0.4, 0.1), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        Transform::from_xyz(0.0, 0.0, -0.8), // Slightly above floor
                    ));
                }
                TileType::Enemy => {
                    // 1. First, spawn a floor tile so there isn't a black hole under the enemy
                    commands.spawn((
                        Sprite {
                            color: Color::srgba(0.5, 0.5, 0.5, 0.2), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        Transform::from_xyz(0.0, 0.0, -1.0),
                    ));

                    // 2. Spawn the actual Enemy Entity (Purple square)
                    commands.spawn((
                        Sprite {
                            color: Color::srgb(0.6, 0.1, 0.8), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        // You would add your custom `Enemy` marker component here eventually
                    ));

                    // 3. Clear this tile from the static map array so entities can walk on it!
                    let index = (y * grid.width) + x;
                    map.tiles[index as usize] = TileType::Empty; 
                }
                TileType::Player => {
                    commands.spawn((
                        Sprite {
                            
                            color: Color::srgba(0.5, 0.5, 0.5, 0.2), 
                            custom_size: Some(Vec2::splat(0.95)), ..default()
                        },
                        GridPos::new(x, y),
                        Transform::from_xyz(0.0, 0.0, -1.0),
                    ));


                    commands.spawn((
                        Sprite {
                            image: asset_server.load("sprites/Donqui.png"),
                            
                            custom_size: Some(Vec2::splat(0.95)),
                            ..default()
                        },
                        GridPos::new(x, y),
                        Player,
                        MoveCooldown::new(0.15),
                        
                    ));
                    let index = (y * grid.width) + x;
                    map.tiles[index as usize] = TileType::Empty; 
                        }


                        TileType::Turret => {
    // 1. Calculate distance to each of the four edges of the map
    let dist_left = x;
    let dist_right = grid.width - 1 - x;
    let dist_bottom = y;
    let dist_top = grid.height - 1 - y;

    // 2. Find the absolute smallest distance
    let min_dist = dist_left.min(dist_right).min(dist_bottom).min(dist_top);

    // 3. Aim opposite the closest wall!
    let aim_dir = if min_dist == dist_left {
        Vec2::new(1.0, 0.0) // On left wall, aim Right
    } else if min_dist == dist_right {
        Vec2::new(-1.0, 0.0) // On right wall, aim Left
    } else if min_dist == dist_top {
        Vec2::new(0.0, -1.0) // On top wall, aim Down
    } else {
        Vec2::new(0.0, 1.0) // On bottom wall, aim Up
    };

    // 4. Spawn a floor tile underneath the turret so it isn't a black void
    commands.spawn((
        Sprite {
            color: Color::srgba(0.5, 0.5, 0.5, 0.2), 
            custom_size: Some(Vec2::splat(0.95)), ..default()
        },
        GridPos::new(x, y),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));

    // 5. Spawn the Turret
    commands.spawn((
        Sprite {
            image: asset_server.load("sprites/Duck.png"),
            custom_size: Some(Vec2::splat(0.95)), ..default()
        },
        GridPos::new(x, y),
        // No Transform needed here, sync_grid_transforms will handle it!
        Turret {
            direction: aim_dir,
        },
        ActionCooldown{
            timer: Timer::from_seconds(rng.gen_range(2.0..=8.5), TimerMode::Repeating)
        }
    ));
    
    // 6. Treat the turret as a solid wall in the GameMap so the player can't walk over it
    let index = (y * grid.width) + x;
    map.tiles[index as usize] = TileType::Wall; 
}
                
            }
        }
    }
    

    commands.spawn((
    // The actual text string
    Text::new("Score: 0"),
    // Font styling is now its own separate component
    TextFont {
        font_size: 40.0,
        ..default()
    },
    // Color is also its own component
    TextColor(Color::WHITE),
    // The Node component acts as our "Flexbox" container for positioning
    Node {
        position_type: PositionType::Absolute,
        top: Val::Px(15.0),
        left: Val::Px(15.0),
        ..default()
    },
    ScoreText, // Tag it so our system can find it!
));


   
}



pub fn player_movement(
    time: Res<Time>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    // We now query for our new cooldown component alongside the GridPos
    mut query: Query<(&mut GridPos, &mut MoveCooldown), With<Player>>,
    map: Res<GameMap>
) {
    if let Ok((mut pos, mut cooldown)) = query.single_mut() {
        
        let mut target_pos = *pos; 
        let mut intent_to_move = false;
        // move on keypress
        if keyboard_input.just_pressed(KeyCode::KeyW) { target_pos.y += 1; intent_to_move = true; }
        else if keyboard_input.just_pressed(KeyCode::KeyS) { target_pos.y -= 1; intent_to_move = true; }
        else if keyboard_input.just_pressed(KeyCode::KeyA) { target_pos.x -= 1; intent_to_move = true; }
        else if keyboard_input.just_pressed(KeyCode::KeyD) { target_pos.x += 1; intent_to_move = true; }

        

        // check every frame for a held keypress
        if !intent_to_move {
            let is_holding = keyboard_input.pressed(KeyCode::KeyW) 
                || keyboard_input.pressed(KeyCode::KeyS)
                || keyboard_input.pressed(KeyCode::KeyA)
                || keyboard_input.pressed(KeyCode::KeyD);

            if is_holding {
                cooldown.timer.tick(time.delta());
                if cooldown.timer.just_finished() {
                    if keyboard_input.pressed(KeyCode::KeyW) { target_pos.y += 1; intent_to_move = true; }
                    else if keyboard_input.pressed(KeyCode::KeyS) { target_pos.y -= 1; intent_to_move = true; }
                    else if keyboard_input.pressed(KeyCode::KeyA) { target_pos.x -= 1; intent_to_move = true; }
                    else if keyboard_input.pressed(KeyCode::KeyD) { target_pos.x += 1; intent_to_move = true; }
                }
            } else {
                 
                // reset so the next tap doesn't suffer from a partial cooldown
                cooldown.timer.reset(); 
            }
        }
        if intent_to_move {
            
            // Because get_tile handles out-of-bounds automatically, this is our ONLY check!
            if map.get_tile(target_pos.x, target_pos.y) != TileType::Wall {
                *pos = target_pos;
                
                if keyboard_input.any_just_pressed([KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD]) {
                    cooldown.timer.reset();
                }
            }
        }
    }
}
    