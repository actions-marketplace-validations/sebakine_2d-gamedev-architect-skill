//! Deterministic 2D citadel grid, solid-wall circle sliding, and raycasting for SOLARIS BREACH.

pub const TILE_SIZE: f32 = 3.0;
pub const GRID_W: usize = 15;
pub const GRID_H: usize = 15;

/// Legend:
/// `#` = obsidian masonry wall
/// `.` = open basalt floor
/// `P` = player spawn (facing north, -Z)
/// `D` = demon sentinel spawn
/// `S` = solar seal collectible
/// `G` = sealed extraction gate (north altar)
/// `B` = torch brazier pillar light anchor (walkable nearby, light source)
const LAYOUT: [&str; GRID_H] = [
    "#######G#######",
    "#..B.......B..#",
    "#..#...D...#..#",
    "#S.#.......#.S#",
    "#..###...###..#",
    "#.............#",
    "#B...#...#...B#",
    "#..D.......D..#",
    "#B...#...#...B#",
    "#.............#",
    "#..###...###..#",
    "#....#...#....#",
    "#..B...S...B..#",
    "#......P......#",
    "###############",
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2d {
    pub x: f32,
    pub z: f32,
}

impl Vec2d {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }

    pub fn length_sq(self) -> f32 {
        self.x * self.x + self.z * self.z
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len <= 1e-6 {
            Self::new(0.0, 0.0)
        } else {
            Self::new(self.x / len, self.z / len)
        }
    }

    pub fn dist(self, other: Self) -> f32 {
        Self::new(self.x - other.x, self.z - other.z).length()
    }
}

#[derive(Clone, Debug)]
pub struct CitadelMap {
    pub walls: [[bool; GRID_W]; GRID_H],
    pub player_spawn: Vec2d,
    pub gate_pos: Vec2d,
    pub demon_spawns: Vec<Vec2d>,
    pub seal_spawns: Vec<Vec2d>,
    pub brazier_positions: Vec<Vec2d>,
}

impl Default for CitadelMap {
    fn default() -> Self {
        Self::standard()
    }
}

impl CitadelMap {
    pub fn standard() -> Self {
        let mut walls = [[false; GRID_W]; GRID_H];
        let mut player_spawn = tile_center(7, 13);
        let mut gate_pos = tile_center(7, 0);
        let mut demon_spawns = Vec::new();
        let mut seal_spawns = Vec::new();
        let mut brazier_positions = Vec::new();

        for (gz, row) in LAYOUT.iter().enumerate() {
            for (gx, ch) in row.chars().enumerate() {
                let pos = tile_center(gx, gz);
                match ch {
                    '#' => walls[gz][gx] = true,
                    'G' => {
                        walls[gz][gx] = true;
                        gate_pos = Vec2d::new(pos.x, pos.z + TILE_SIZE * 0.55);
                    }
                    'P' => player_spawn = pos,
                    'D' => demon_spawns.push(pos),
                    'S' => seal_spawns.push(pos),
                    'B' => brazier_positions.push(pos),
                    _ => {}
                }
            }
        }

        Self {
            walls,
            player_spawn,
            gate_pos,
            demon_spawns,
            seal_spawns,
            brazier_positions,
        }
    }

    pub fn is_solid_tile(&self, gx: i32, gz: i32) -> bool {
        if gx < 0 || gz < 0 || gx >= GRID_W as i32 || gz >= GRID_H as i32 {
            return true;
        }
        self.walls[gz as usize][gx as usize]
    }

    pub fn is_solid_world(&self, pos: Vec2d) -> bool {
        let gx = (pos.x / TILE_SIZE).floor() as i32;
        let gz = (pos.z / TILE_SIZE).floor() as i32;
        self.is_solid_tile(gx, gz)
    }

    /// Resolve circle-vs-tile-grid movement with independent axis sliding so players never clip walls.
    pub fn move_with_slide(&self, origin: Vec2d, delta: Vec2d, radius: f32) -> Vec2d {
        let try_x = Vec2d::new(origin.x + delta.x, origin.z);
        let x = if self.collides_circle(try_x, radius) {
            origin.x
        } else {
            try_x.x
        };
        let try_z = Vec2d::new(x, origin.z + delta.z);
        let z = if self.collides_circle(try_z, radius) {
            origin.z
        } else {
            try_z.z
        };
        Vec2d::new(x, z)
    }

    pub fn collides_circle(&self, center: Vec2d, radius: f32) -> bool {
        let min_gx = ((center.x - radius) / TILE_SIZE).floor() as i32;
        let max_gx = ((center.x + radius) / TILE_SIZE).floor() as i32;
        let min_gz = ((center.z - radius) / TILE_SIZE).floor() as i32;
        let max_gz = ((center.z + radius) / TILE_SIZE).floor() as i32;
        for gz in min_gz..=max_gz {
            for gx in min_gx..=max_gx {
                if !self.is_solid_tile(gx, gz) {
                    continue;
                }
                let rx0 = gx as f32 * TILE_SIZE;
                let rx1 = rx0 + TILE_SIZE;
                let rz0 = gz as f32 * TILE_SIZE;
                let rz1 = rz0 + TILE_SIZE;
                let closest_x = center.x.clamp(rx0, rx1);
                let closest_z = center.z.clamp(rz0, rz1);
                let dx = center.x - closest_x;
                let dz = center.z - closest_z;
                if dx * dx + dz * dz < radius * radius {
                    return true;
                }
            }
        }
        false
    }

    /// True if an unobstructed straight ray connects `a` and `b`.
    pub fn has_line_of_sight(&self, a: Vec2d, b: Vec2d) -> bool {
        let dist = a.dist(b);
        if dist <= 0.05 {
            return true;
        }
        let steps = (dist / 0.25).ceil() as usize;
        for i in 1..steps {
            let t = i as f32 / steps as f32;
            let p = Vec2d::new(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t);
            if self.is_solid_world(p) {
                return false;
            }
        }
        true
    }
}

pub fn tile_center(gx: usize, gz: usize) -> Vec2d {
    Vec2d::new((gx as f32 + 0.5) * TILE_SIZE, (gz as f32 + 0.5) * TILE_SIZE)
}
