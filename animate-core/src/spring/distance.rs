pub trait Distance {
    fn distance(&self, other: &Self) -> f32;

    #[inline]
    fn is_distance_within(&self, other: &Self, epsilon: f32) -> bool {
        self.distance(other) < epsilon
    }
}

#[cfg(test)]
mod tests {
    use crate::spring::{Distance, Settled};

    #[test]
    fn distance_and_settled_methods_do_not_collide_in_scope() {
        let velocity: f32 = 0.0005;
        let current: f32 = 1.0;
        let target: f32 = 1.0005;
        assert!(velocity.is_within_epsilon(0.001));
        assert!(current.is_distance_within(&target, 0.001));

        let int_vel: i32 = 0;
        assert!(int_vel.is_within_epsilon(0.001));
        assert!(int_vel.is_distance_within(&0, 0.001));
    }
}
