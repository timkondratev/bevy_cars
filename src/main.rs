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
                player_input_system,
                fire_gun,
                apply_velocity_system,
                bullet_behavior_system,
            ),
        )
        .run();
}


// RESOURCES

#[derive(Resource)]
pub struct GameAssets {
    pub player_texture: Handle<Image>,
    pub bullet_texture: Handle<Image>,
}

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

            // World is 1200 × 640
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

#[derive(Component)]
pub struct BulletData {
    pub distance_left: f32,
}

impl BulletData {
    pub fn new(range: f32) -> Self {
        Self { distance_left: range }
    }
}

#[derive(Component, Debug, Default)]
pub struct Gun {
    pub next_fire_time: f64,   // absolute simulation time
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
    asset_server: Res<AssetServer>,
) {
    let player_texture: Handle<Image> = asset_server.load("textures/ship_C.png");
    let bullet_texture: Handle<Image> = asset_server.load("textures/bullet.png");
    
    commands.insert_resource(GameAssets {
        player_texture: player_texture.clone(), 
        bullet_texture: bullet_texture.clone()
    });
    // Camera
    commands.spawn(Camera2d);

    // Player
    commands.spawn((
        Sprite::from_image(player_texture.clone()),
        Player,
        Collider::new(50.0),
        Velocity::default(),
        Health::new(),
        Gun::default(),
        Transform::default(),
    ));
}


/// Reads input and sets velocity. Does NOT move the player.
fn player_input_system(
    conf: Res<GameConfig>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    query: Query<&mut Velocity, With<Player>>,
) {
    for mut vel in query{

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

        vel.angular = rotation_factor * conf.vehicle_turn_rate;
        vel.linear = movement_factor * conf.vehicle_max_speed;
    }
}

/// Applies velocity to any entity with Transform + Velocity
fn apply_velocity_system(
    time: Res<Time>,
    mut query: Query<( &mut Transform, &Velocity )>,
) {
    let dt = time.delta_secs();

    for (mut transform, vel) in query.iter_mut() {
        // Rotation
        if vel.angular != 0.0 {
            transform.rotate_z(vel.angular * dt);
        }

        // Movement (forward)
        if vel.linear != 0.0 {
            let dir = transform.rotation * Vec3::Y;
            transform.translation += dir * vel.linear * dt;
        }

        // (Optional) Bound inside world only for player; skip for bullets
        // You can add a filter if needed.
    }
}

fn fire_gun(
    mut commands: Commands,
    time: Res<Time>,
    conf: Res<GameConfig>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut q: Query<(&Transform, &mut Gun), With<Player>>,
    game_assets: Res<GameAssets>,
) {
    let (transform, mut gun) = match q.single_mut() {
        Ok(v) => v,
        Err(_) => return,
    };

    // Player is pressing fire?
    if !keyboard.pressed(KeyCode::KeyX) {
        return;
    }

    let now = time.elapsed_secs_f64();

    // Can we fire again?
    if now >= gun.next_fire_time {
        // Schedule next shot
        let fire_delay = 1.0 / conf.fire_rate as f64;
        gun.next_fire_time = now + fire_delay;

        // spawn bullet
        let tex = game_assets.bullet_texture.clone();
        let spawn_pos = transform.translation + (transform.rotation * Vec3::Y) * 30.0;

        commands.spawn((
            Bullet,
            BulletData::new(conf.bullet_range),
            Collider::new(4.0),
            Velocity {
                linear: conf.bullet_speed,
                angular: 0.0,
            },
            Sprite::from_image(tex),
            Transform::from_translation(spawn_pos).with_rotation(transform.rotation),
        ));
    }
}


fn bullet_behavior_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &Velocity, &mut BulletData)>,
) {
    let dt = time.delta_secs();

    for (entity, vel, mut bullet) in query.iter_mut() {
        let distance = vel.linear.abs() * dt;
        bullet.distance_left -= distance;

        if bullet.distance_left <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}
