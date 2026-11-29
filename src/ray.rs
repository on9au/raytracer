use crate::vec3::{Point3, Vec3};

#[derive(Debug, Clone, Default)]
pub struct Ray {
    origin: Point3,
    direction: Vec3,
}

impl Ray {
    pub fn new(origin: impl Into<Point3>, direction: impl Into<Vec3>) -> Self {
        let origin = origin.into();
        let direction = direction.into();
        Self { origin, direction }
    }

    pub fn origin(&self) -> &Point3 {
        &self.origin
    }

    pub fn direction(&self) -> &Vec3 {
        &self.direction
    }

    pub fn at(&self, t: f64) -> Point3 {
        self.origin + t * self.direction
    }
}
