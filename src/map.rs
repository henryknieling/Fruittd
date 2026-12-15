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

/// Water rectangles in world coordinates, configured per map.
#[derive(Resource, Default)]
pub struct WaterAreas(pub Vec<Rect>);

impl WaterAreas {
    pub fn overlaps(&self, center: Vec2, radius: f32) -> bool {
        self.0
            .iter()
            .any(|area| center.distance_squared(center.clamp(area.min, area.max)) < radius * radius)
    }
}

#[derive(Clone, Copy)]
pub struct PathPoint {
    pub position: Vec2,
    pub next: usize,
    pub progress: f32,
}

impl Path {
    /// Shortest distance from a point to the path.
    pub fn distance_to(&self, p: Vec2) -> f32 {
        self.0
            .windows(2)
            .map(|w| p.distance(project_onto_segment(p, w[0], w[1])))
            .fold(f32::MAX, f32::min)
    }

    /// Project onto the route up to the fruit, including earlier stretches across a bend.
    pub fn closest_traversed_point(
        &self,
        point: Vec2,
        fruit_next: usize,
        fruit_pos: Vec2,
    ) -> Option<PathPoint> {
        let waypoints = self.0.get(..=fruit_next)?;
        let mut closest = None;
        let mut closest_distance = f32::INFINITY;
        let mut progress = 0.0;
        for (index, segment) in waypoints.windows(2).enumerate() {
            let next = index + 1;
            let start = segment[0];
            let end = if next == fruit_next {
                fruit_pos
            } else {
                segment[1]
            };
            let position = project_onto_segment(point, start, end);
            let distance = point.distance_squared(position);
            // A tie at a corner keeps the later segment.
            if distance <= closest_distance {
                closest_distance = distance;
                closest = Some(PathPoint {
                    position,
                    next,
                    progress: progress + start.distance(position),
                });
            }
            progress += start.distance(end);
        }
        closest
    }
}

fn project_onto_segment(point: Vec2, start: Vec2, end: Vec2) -> Vec2 {
    let segment = end - start;
    let t = (point - start).dot(segment) / segment.length_squared().max(f32::EPSILON);
    start + segment * t.clamp(0.0, 1.0)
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
        app.init_resource::<WaterAreas>()
            .insert_resource(Path(vec![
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
            .add_systems(Startup, (draw_path, draw_water));
    }
}

fn draw_water(mut commands: Commands, water: Res<WaterAreas>) {
    for area in &water.0 {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.20, 0.56, 0.73), area.size()),
            Transform::from_translation(area.center().extend(-1.0)),
        ));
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
