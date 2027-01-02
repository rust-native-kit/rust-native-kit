//! A flat bounding-volume hierarchy in preorder. Skipping a missed subtree
//! is one index jump. Queries don't allocate a stack or scan every face.
use super::{Face, NONE, Vec3};

#[derive(Debug)]
struct Node {
    min: Vec3,
    max: Vec3,
    face: u32,
    end: u32,
}

#[derive(Debug)]
pub(super) struct Index(Vec<Node>);
impl Index {
    pub(super) fn build(vertices: &[Vec3], faces: &[Face]) -> Self {
        let mut index = Self(Vec::with_capacity(2 * faces.len()));
        let mut permutation: Vec<_> = (0..faces.len() as u32).collect();
        index.partition(vertices, faces, &mut permutation);
        index
    }
    fn partition(&mut self, vertices: &[Vec3], faces: &[Face], ids: &mut [u32]) {
        let at = self.0.len();
        let mut min = Vec3::INFINITY;
        let mut max = Vec3::NEG_INFINITY;
        for id in ids.iter().copied() {
            for vertex in faces[id as usize].vertices {
                let point = vertices[vertex as usize];
                min = min.min(point);
                max = max.max(point);
            }
        }
        self.0.push(Node {
            min,
            max,
            face: NONE,
            end: 0,
        });
        if ids.len() == 1 {
            self.0[at].face = ids[0];
        } else {
            let axis = (max - min).max_position();
            let middle = ids.len() / 2;
            ids.select_nth_unstable_by(middle, |&a, &b| {
                faces[a as usize].center[axis]
                    .total_cmp(&faces[b as usize].center[axis])
                    .then_with(|| a.cmp(&b))
            });
            let (left, right) = ids.split_at_mut(middle);
            self.partition(vertices, faces, left);
            self.partition(vertices, faces, right);
        }
        self.0[at].end = self.0.len() as u32;
    }

    pub(super) fn visit(&self, at: Vec3, height: f32, mut visit: impl FnMut(u32)) {
        let mut index = 0;
        while index < self.0.len() {
            let node = &self.0[index];
            if at.x < node.min.x
                || at.x > node.max.x
                || at.z < node.min.z
                || at.z > node.max.z
                || at.y + height < node.min.y
                || at.y - height > node.max.y
            {
                index = node.end as usize;
            } else {
                if node.face != NONE {
                    visit(node.face);
                }
                index += 1;
            }
        }
    }
}
