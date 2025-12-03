use bevy::prelude::*;


fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .insert_resource(GameConfig::default())
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .add_systems(Startup, setup)
        .add_systems(
            FixedUpdate,
            (
                player_movement_system,
                fire_gun,
            ),
        )
        .run();
}


// RESOURCES

#[derive(Resource)]
pub struct GameConfig {
    // Cars
    pub vehicle_max_speed: f32,
    pub vehicle_turn_rate: f32,

    // Gun
    pub fire_rate: f32,       // bullets per second
    pub bullet_speed: f32,    // units per second
    pub bullet_range: f32,    // max travel distance

    // World
    pub world_size: Vec2,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            vehicle_max_speed: 400.0,
            vehicle_turn_rate: 5.0,

            fire_rate: 4.0,             // 4 shots per second
            bullet_speed: 900.0,
            bullet_range: 600.0,

            // World is 2048 × 2048
            world_size: Vec2::new(1200.0, 640.0),
        }
    }
}


// COMPONENTS

#[derive(Component, Debug, Default)]
pub struct Velocity {
    /// linear speed
    pub linear: f32,

    /// rotation speed (radians/sec)
    pub angular: f32,
}

#[derive(Component, Debug)]
pub struct Health {
    pub alive: bool,
}

impl Health {
    pub fn new() -> Self {
        Self { alive: true }
    }
}

#[derive(Component)]
pub struct Collider {
    pub radius: f32,
}

impl Collider {
    pub fn new(radius: f32) -> Self {
        Self { radius }
    }
}

// TODO !!!
#[derive(Component)]
pub struct BulletData {
    pub distance_left: f32,
}

#[derive(Component)]
pub struct CooldownFire {
    pub timer: Timer,
}

impl CooldownFire {
    pub fn new(rate_per_sec: f32) -> Self {
        let mut t = Timer::from_seconds(1.0 / rate_per_sec, TimerMode::Repeating);
        // make it shootable immediately
        t.set_elapsed(t.duration());
        Self { timer: t }
    }
}

impl BulletData {
    pub fn new(range: f32) -> Self {
        Self { distance_left: range }
    }
}

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Bullet;



/// The origin is at the center of the screen.
fn setup(
    mut commands: Commands, 
    config: Res<GameConfig>,
    asset_server: Res<AssetServer>
) {
    let ship_handle = asset_server.load("textures/ship_C.png");

    commands.spawn(Camera2d);

    // Player
    commands.spawn((
        Sprite::from_image(ship_handle),
        Player,
        Collider::new(50.0),
        Health::new(),
        CooldownFire::new(config.fire_rate),

    ));

}

/// Demonstrates applying rotation and movement based on keyboard input.
fn player_movement_system(
    time: Res<Time>,
    conf: Res<GameConfig>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Single<&mut Transform, With<Player>>,
) {
    let mut transform = query.into_inner();

    let mut rotation_factor = 0.0;
    let mut movement_factor = 0.0;

    if keyboard_input.pressed(KeyCode::ArrowLeft) {
        rotation_factor += 1.0;
    }

    if keyboard_input.pressed(KeyCode::ArrowRight) {
        rotation_factor -= 1.0;
    }

    if keyboard_input.pressed(KeyCode::ArrowUp) {
        movement_factor += 1.0;
    }

    if keyboard_input.pressed(KeyCode::ArrowDown) {
        movement_factor -= 1.0;
    }

    // Update the ship rotation around the Z axis (perpendicular to the 2D plane of the screen)
    transform.rotate_z(rotation_factor * conf.vehicle_turn_rate * time.delta_secs());

    // Get the ship's forward vector by applying the current rotation to the ships initial facing
    // vector
    let movement_direction = transform.rotation * Vec3::Y;
    // Get the distance the ship will move based on direction, the ship's movement speed and delta
    // time
    let movement_distance = movement_factor * conf.vehicle_max_speed * time.delta_secs();
    // Create the change in translation using the new movement direction and distance
    let translation_delta = movement_direction * movement_distance;
    // Update the ship translation with our new translation delta
    transform.translation += translation_delta;

    // Bound the ship within the invisible level bounds
    let extents = Vec3::from((conf.world_size / 2.0, 0.0));
    transform.translation = transform.translation.min(extents).max(-extents);

    info!("Translation: {}", translation_delta);
}

fn fire_gun(
    mut commands: Commands,
    time: Res<Time>,
    conf: Res<GameConfig>,
    keyboard: Res<ButtonInput<KeyCode>>,
    query: Query<(&Transform, &mut CooldownFire), With<Player>>,
){
    for (transform, mut cooldown) in query {
        
        cooldown.timer.tick(time.delta());

        if keyboard.just_pressed(KeyCode::KeyX) {
            if cooldown.timer.is_finished() {
                commands.spawn((
                    Bullet,
                    BulletData::new(conf.bullet_range),
                    Collider::new(4.0),
                    Transform::from_translation(
                        transform.translation + transform.forward() * 20.0 // spawn in front
                    ),
                ));
                cooldown.timer.reset();
            }
        }
    }
}
