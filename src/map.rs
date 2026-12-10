use bevy::prelude::*;

pub const WIDTH: f32 = 1024.0;
pub const HEIGHT: f32 = 640.0;
pub const PATH_WIDTH: f32 = 48.0;

/// Wegpunkte, denen die Früchte folgen.
#[derive(Resource)]
pub struct Path(pub Vec<Vec2>);

impl Path {
    /// Kürzester Abstand eines Punktes zum Weg.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_to_path() {
        let path = Path(vec![Vec2::ZERO, Vec2::new(100.0, 0.0)]);
        assert_eq!(path.distance_to(Vec2::new(50.0, 10.0)), 10.0);
        assert_eq!(path.distance_to(Vec2::new(-30.0, 0.0)), 30.0);
    }
}

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Path(vec![
            Vec2::new(-560.0, 200.0),
            Vec2::new(-300.0, 200.0),
            Vec2::new(-300.0, -180.0),
            Vec2::new(0.0, -180.0),
            Vec2::new(0.0, 150.0),
            Vec2::new(300.0, 150.0),
            Vec2::new(300.0, -100.0),
            Vec2::new(560.0, -100.0),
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
            Sprite::from_color(color, size),
            Transform::from_translation(mid.extend(0.0)),
        ));
    }
}
