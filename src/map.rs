use bevy::prelude::*;

pub const WIDTH: f32 = 1280.0;
pub const HEIGHT: f32 = 720.0;
pub const PATH_WIDTH: f32 = 48.0;
/// Width of the right sidebar (UI); nothing can be built there.
pub const SIDEBAR_WIDTH: f32 = 260.0;
/// Height of the shop bar at the bottom.
pub const SHOP_HEIGHT: f32 = 110.0;
/// Height of the status bar at the top.
pub const HUD_HEIGHT: f32 = 50.0;

/// Waypoints the fruits follow.
#[derive(Resource)]
pub struct Path(pub Vec<Vec2>);

impl Path {
    /// Shortest distance from a point to the path.
    pub fn distance_to(&self, p: Vec2) -> f32 {
        self.0
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                p.distance(a + ab * t)
            })
            .fold(f32::MAX, f32::min)
    }
}

/// Is the point inside the buildable area (not under the UI)?
pub fn in_play_area(p: Vec2) -> bool {
    p.x < WIDTH / 2.0 - SIDEBAR_WIDTH
        && p.x > -WIDTH / 2.0
        && p.y < HEIGHT / 2.0 - HUD_HEIGHT
        && p.y > -HEIGHT / 2.0 + SHOP_HEIGHT
}

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Path(vec![
            Vec2::new(-680.0, 220.0),
            Vec2::new(-480.0, 220.0),
            Vec2::new(-480.0, -170.0),
            Vec2::new(-230.0, -170.0),
            Vec2::new(-230.0, 200.0),
            Vec2::new(30.0, 200.0),
            Vec2::new(30.0, -170.0),
            Vec2::new(250.0, -170.0),
            Vec2::new(250.0, 80.0),
            Vec2::new(WIDTH / 2.0 - SIDEBAR_WIDTH + 30.0, 80.0),
        ]))
        .add_systems(Startup, draw_path);
    }
}

fn draw_path(mut commands: Commands, path: Res<Path>) {
    let color = Color::srgb(0.8, 0.7, 0.5);
    for w in path.0.windows(2) {
        let (a, b) = (w[0], w[1]);
        let mid = (a + b) / 2.0;
        let size = (b - a).abs() + Vec2::splat(PATH_WIDTH);
        commands.spawn((
            crate::HiddenInMenu,
            Sprite::from_color(color, size),
            Transform::from_translation(mid.extend(0.0)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_to_path() {
        let path = Path(vec![Vec2::ZERO, Vec2::new(100.0, 0.0)]);
        assert_eq!(path.distance_to(Vec2::new(50.0, 10.0)), 10.0);
        assert_eq!(path.distance_to(Vec2::new(-30.0, 0.0)), 30.0);
    }

    #[test]
    fn ui_areas_are_not_buildable() {
        assert!(in_play_area(Vec2::ZERO));
        assert!(!in_play_area(Vec2::new(WIDTH / 2.0 - 10.0, 0.0)));
        assert!(!in_play_area(Vec2::new(0.0, -HEIGHT / 2.0 + 10.0)));
    }
}
