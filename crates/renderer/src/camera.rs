use glam::{Vec2, Vec3};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Camera {
    pub viewport: [f32; 2],
    pub extent: [u32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    // pan in projected blocks so resizing never rounds a pixel offset back and forth
    offset: Vec2,
}

impl Camera {
    pub const RADIANS_PER_PIXEL: f32 = 0.009;

    pub fn new(extent: [u32; 3], viewport: [f32; 2]) -> Self {
        Self {
            viewport,
            extent,
            yaw: std::f32::consts::FRAC_PI_4,
            pitch: 0.54,
            zoom: 1.,
            offset: Vec2::ZERO,
        }
    }

    // a hidden selection should not catch a passing drag or a window resize
    pub fn inspection_pivot(self, key: u32) -> Option<u32> {
        let [x, y] = self.center_of(key);
        let [w, h] = self.viewport;
        (self.zoom > 1. && (0.0..=w).contains(&x) && (0.0..=h).contains(&y)).then_some(key)
    }

    pub fn resize(&mut self, viewport: [f32; 2], inspected: Option<u32>) {
        let previous = *self;
        self.viewport = viewport;
        if let Some(key) = inspected.and_then(|k| previous.inspection_pivot(k)) {
            let position = Vec2::from(previous.center_of(key)) / Vec2::from(previous.viewport);
            let target = position * Vec2::from(viewport);
            self.pan((target - Vec2::from(self.center_of(key))).to_array());
        }
    }

    pub fn orbit(&mut self, delta: [f32; 2], pivot: Option<u32>) {
        let keep = pivot.map(|key| (key, self.center_of(key)));
        self.yaw =
            (self.yaw - delta[0] * Self::RADIANS_PER_PIXEL).rem_euclid(std::f32::consts::TAU);
        self.pitch = (self.pitch + delta[1] * Self::RADIANS_PER_PIXEL).clamp(-1.568, 1.568);
        if let Some((key, [x, y])) = keep {
            let [u, v] = self.center_of(key);
            self.pan([x - u, y - v]);
        }
    }

    pub fn pan(&mut self, pixels: [f32; 2]) {
        self.offset += Vec2::from(pixels) / self.scale();
    }

    pub fn zoom_at(&mut self, point: [f32; 2], factor: f32) {
        let delta = Vec2::from(point) - Vec2::from(self.viewport) * 0.5;
        let scale = self.scale();
        self.zoom = (self.zoom * factor).clamp(0.06, 4096.);
        self.offset += delta / self.scale() - delta / scale;
    }

    pub fn scale(self) -> f32 {
        let [w, h, d] = self.extent.map(|v| v as f32);
        let width = (w + d) * std::f32::consts::FRAC_1_SQRT_2;
        let height = 0.54f32.cos() * h + 0.54f32.sin() * width;
        let [x, y] = self.viewport;
        let available = ((x - 100.).max(x * 0.7) / width).min((y - 164.).max(y * 0.6) / height);
        available.min(112.) * self.zoom
    }

    fn basis(self) -> [Vec3; 3] {
        let (sy, cy) = self.yaw.sin_cos();
        let (sp, cp) = self.pitch.sin_cos();
        let back = Vec3::new(sy * cp, sp, cy * cp);
        let right = Vec3::new(cy, 0., -sy);
        [right, back.cross(right), back]
    }

    pub fn rows(self) -> [[f32; 4]; 4] {
        let [right, up, back] = self.basis();
        let scale = self.scale();
        let extent = Vec3::from(self.extent.map(|v| v as f32));
        let [width, height] = self.viewport;
        let shift = self.offset * scale;
        [
            (right * scale * 2. / width)
                .extend(2. * shift.x / width)
                .to_array(),
            (up * scale * 2. / height)
                .extend(-2. * shift.y / height)
                .to_array(),
            (-back / (extent.length() + 16.)).extend(0.5).to_array(),
            (extent * 0.5).extend(scale).to_array(),
        ]
    }

    pub fn project(self, point: [f32; 3]) -> [f32; 2] {
        let [right, up, _] = self.basis();
        let p = Vec3::from(point) - Vec3::from(self.extent.map(|v| v as f32)) * 0.5;
        (Vec2::from(self.viewport) * 0.5
            + (self.offset + Vec2::new(right.dot(p), -up.dot(p))) * self.scale())
        .to_array()
    }

    // project each palette entry once, then fit the actual included shapes and decorations
    pub fn thumbnail(grid: &crate::Grid) -> Self {
        let viewport = blueprint::THUMBNAIL.map(|v| v as f32);
        let extent = grid.bounds.size();
        let mut camera = Self::new(extent, viewport);
        let [right, up, _] = camera.basis();
        let project = |p: Vec3| Vec2::new(right.dot(p), -up.dot(p));
        let blank = (Vec2::splat(f32::INFINITY), Vec2::splat(f32::NEG_INFINITY));
        let shape_bounds = |s: &blueprint::Shape| {
            let (mut min, mut max) = blank;
            for face in &grid.models.faces[s.start as usize..s.end as usize] {
                let v = |i: usize| Vec3::from_slice(&face[i]);
                let origin = project(v(0));
                let u = project(v(1));
                let v = project(v(2));
                min = min.min(origin + u.min(Vec2::ZERO) + v.min(Vec2::ZERO));
                max = max.max(origin + u.max(Vec2::ZERO) + v.max(Vec2::ZERO));
            }
            (min, max)
        };
        let shapes = grid
            .models
            .states
            .iter()
            .map(shape_bounds)
            .collect::<Vec<_>>();
        let [w, _, d] = extent;
        let cell = |k: u32| {
            project(Vec3::new(
                (k % w) as f32,
                (k / w / d) as f32,
                (k / w % d) as f32,
            ))
        };
        let (mut min, mut max) = blank;
        let mut merge = |(a, b): (Vec2, Vec2), offset: Vec2| {
            min = min.min(a + offset);
            max = max.max(b + offset);
        };
        for (i, &id) in grid.cells.iter().enumerate() {
            if id != 0 && grid.selection.included(i as u32) {
                merge(shapes[id as usize], cell(i as u32));
            }
        }
        for detail in &grid.models.extras {
            if grid.selection.included(detail.key) {
                let origin = if detail.key < grid.bounds.volume() {
                    cell(detail.key)
                } else {
                    Vec2::ZERO
                };
                merge(shape_bounds(&detail.shape), origin);
            }
        }
        if min.is_finite() && max.is_finite() {
            let size = (max - min).max(Vec2::splat(0.1));
            let scale = (Vec2::from(viewport) / size).min_element() * 0.82;
            camera.zoom = scale / camera.scale();
            let center = project(Vec3::from(extent.map(|v| v as f32)) * 0.5);
            camera.offset = center - (min + max) * 0.5;
        }
        camera
    }

    pub fn center_of(self, key: u32) -> [f32; 2] {
        let [w, _, d] = self.extent;
        self.project([key % w, key / w / d, key / w % d].map(|v| v as f32 + 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orbit_and_cursor_zoom_keep_the_same_pivot() {
        let mut camera = Camera::new([35, 11, 23], [1024., 768.]);
        let pivot = [17.5, 5.5, 11.5];
        camera.pan([70., -25.]);
        for _ in 0..100 {
            camera.orbit([48., 8.], None);
            assert_eq!(camera.project(pivot), [582., 359.]);
        }
        let p = [19., 0., 5.];
        let before = camera.project(p);
        camera.zoom_at(before, 2.4);
        for (x, y) in before.into_iter().zip(camera.project(p)) {
            assert!((x - y).abs() < 0.001);
        }
    }

    #[test]
    fn resizing_keeps_a_visible_close_up_in_place() {
        let mut camera = Camera::new([7, 6, 6], [1440., 848.]);
        let stair = 6 + 7 * (3 + 6 * 3);
        let point = camera.center_of(stair);
        camera.zoom_at(point, 5.);
        camera.orbit([456., -349.], Some(stair));
        let relative = Vec2::from(point) / Vec2::from(camera.viewport);
        for size in [[820., 558.], [1920., 1028.], [950., 960.], [1440., 848.]] {
            camera.resize(size, Some(stair));
            let expected = relative * Vec2::from(size);
            assert!(expected.distance(Vec2::from(camera.center_of(stair))) < 0.01);
            assert_eq!(camera.zoom, 5.);
        }
    }

    #[test]
    fn returning_to_the_same_window_restores_the_exact_projection() {
        let mut camera = Camera::new([121, 69, 55], [1280., 788.]);
        for _ in 0..2 {
            camera.zoom_at([589., 501.], (325f32 * 0.0025).exp());
        }
        let rows = camera.rows();
        for size in [[820., 558.], [1440., 848.], [1920., 1028.], [1280., 788.]] {
            camera.resize(size, None);
        }
        assert_eq!(camera.rows(), rows);
    }

    #[test]
    fn resizing_keeps_the_same_view_center_without_a_visible_close_up() {
        let mut camera = Camera::new([7, 6, 6], [1440., 848.]);
        let point = [6.5, 3.5, 3.5];
        let [x, y] = camera.project(point);
        camera.pan([720. - x, 424. - y]);
        let at_center = |c: Camera| {
            let center = Vec2::from(c.viewport) * 0.5;
            assert!(center.distance(Vec2::from(c.project(point))) < 0.01);
        };
        at_center(camera);
        camera.resize([820., 558.], Some(0));
        at_center(camera);
        camera.zoom_at([410., 279.], 8.);
        camera.resize([1440., 848.], None);
        at_center(camera);
        assert_eq!(camera.inspection_pivot(0), None);
        camera.resize([820., 558.], Some(0));
        at_center(camera);
    }

    #[test]
    fn keep_a_zoomed_inspection_under_the_pointer_on_both_sides_of_the_layer() {
        let mut camera = Camera::new([185, 250, 206], [1440., 848.]);
        let key = 113 + 185 * (113 + 206 * 68);
        assert_eq!(camera.inspection_pivot(key), None);
        let point = camera.center_of(key);
        camera.zoom_at(point, 15.);
        let pivot = camera.inspection_pivot(key);
        assert_eq!(pivot, Some(key));
        for i in 0..180 {
            camera.orbit([9., if i < 80 { -8. } else { 6. }], pivot);
            for (x, y) in point.into_iter().zip(camera.center_of(key)) {
                assert!((x - y).abs() < 0.02);
            }
        }
        camera.pan([1500., 0.]);
        assert_eq!(camera.inspection_pivot(key), None);
    }
}
