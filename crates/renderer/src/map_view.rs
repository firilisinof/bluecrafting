use blueprint::{TILE, WORLD_LIMIT};

pub type Tile = [i32; 2];

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MapView {
    pub center: [f64; 2],
    pub size: [f64; 2],
    pub scale: f64,
}

impl MapView {
    pub fn new(spawn: [i32; 2]) -> Self {
        Self {
            center: spawn.map(|n| f64::from(n) + 0.5),
            size: [1.; 2],
            scale: 3.0,
        }
    }

    pub fn jump(&mut self, point: [i32; 2]) {
        self.center = point.map(|v| f64::from(v) + 0.5);
    }

    pub fn resize(&mut self, width: f64, height: f64) {
        self.size = [width.max(1.), height.max(1.)];
        self.zoom(self.midpoint(), 1.);
    }

    pub fn midpoint(&self) -> [f64; 2] {
        self.size.map(|v| v * 0.5)
    }

    pub fn world(&self, point: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|i| self.center[i] + (point[i] - self.size[i] * 0.5) / self.scale)
    }

    pub fn pixel(&self, point: [f64; 2]) -> [f64; 2] {
        std::array::from_fn(|i| (point[i] - self.center[i]) * self.scale + self.size[i] * 0.5)
    }

    pub fn pan(&mut self, delta: [f64; 2]) {
        let edge = f64::from(WORLD_LIMIT);
        self.center = std::array::from_fn(|i| {
            (self.center[i] - delta[i] / self.scale).clamp(-edge + 0.5, edge + 0.5)
        })
    }

    pub fn zoom(&mut self, point: [f64; 2], factor: f64) {
        let before = self.world(point);
        // reserve two rows of the atlas for partially visible edges
        let min = (self.size[0].max(self.size[1]) / (30. * f64::from(TILE))).clamp(0.5, 48.);
        self.scale = (self.scale * factor).clamp(min, 48.);
        let after = self.pixel(before);
        self.pan([point[0] - after[0], point[1] - after[1]]);
    }

    pub fn visible(&self) -> Vec<Tile> {
        let tile = |p: [f64; 2]| self.world(p).map(|v| (v / f64::from(TILE)).floor() as i32);
        let [x0, z0] = tile([0.; 2]);
        let [x1, z1] = tile(self.size);
        let mut keys: Vec<_> = (z0..=z1)
            .flat_map(|z| (x0..=x1).map(move |x| [x, z]))
            .collect();
        let distance = |k: &Tile| {
            let d = |i: usize| (f64::from(k[i]) + 0.5) * f64::from(TILE) - self.center[i];
            (d(0) * d(0) + d(1) * d(1)) as u64
        };
        keys.sort_unstable_by_key(distance);
        keys
    }

    pub fn rect(&self, key: Tile, slot: u32) -> [f32; 6] {
        let [x, z] = self.pixel(key.map(|v| f64::from(v * TILE)));
        let [w, h] = self.size;
        let edge = f64::from(TILE) * self.scale;
        [
            (2. * x / w - 1.) as f32,
            (1. - 2. * z / h) as f32,
            (2. * edge / w) as f32,
            (-2. * edge / h) as f32,
            (slot % 32 * 64) as f32,
            (slot / 32 * 64) as f32,
        ]
    }
}

pub fn parse_location(text: &str) -> Option<[i32; 2]> {
    let (a, b) = text.split_once(',')?;
    let parse = |v: &str| {
        v.trim()
            .replace('−', "-")
            .parse::<i32>()
            .ok()
            .filter(|n| n.unsigned_abs() <= WORLD_LIMIT as u32)
    };
    Some([parse(a)?, parse(b)?])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cursor_anchor_and_signed_input() {
        let mut v = MapView::new(parse_location("-1, −65").unwrap());
        v.resize(1280., 760.);
        assert_eq!(v.visible()[0], [-1, -2]);
        let p = [113., 255.];
        let before = v.world(p);
        v.zoom(p, 1.8);
        assert!(
            v.world(p)
                .iter()
                .zip(before)
                .all(|(a, b)| (a - b).abs() < 0.00001)
        );
        v.resize(5000., 3200.);
        v.zoom([0.; 2], 0.01);
        assert!(v.visible().len() <= 1024);
        assert!(parse_location("99999999,0").is_none());
        assert!(parse_location("1,2,3").is_none());
    }
}
