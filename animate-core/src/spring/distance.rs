pub trait Distance {
    fn distance(&self, other: &Self) -> f32;

    #[inline]
    fn is_within_epsilon(&self, other: &Self, epsilon: f32) -> bool {
        self.distance(other) < epsilon
    }
}
