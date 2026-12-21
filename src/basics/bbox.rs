use std::cmp::max;
use std::cmp::min;

pub struct BBox {
    top: i32,
    bot: i32,
    left: i32,
    right: i32,
}

impl BBox {
    pub fn new() -> Self {
        Self {
            top: i32::MIN,
            bot: i32::MAX,
            left: i32::MAX,
            right: i32::MIN,
        }
    }

    pub fn clear(self: &mut Self) -> &mut Self {
        self.top = i32::MIN;
        self.right = i32::MIN;
        self.left = i32::MAX;
        self.bot = i32::MAX;
        self
    }

    pub fn add_box(self: &mut Self, other: &mut BBox) -> &mut Self {
        self.left = min(self.left, other.left);
        self.right = max(self.right, other.right);
        self.bot = min(self.bot, other.bot);
        self.top = max(self.top, other.top);
        self
    }

    pub fn add_point(self: &mut Self, x: i32, y: i32) -> &mut Self {
        self.left = min(self.left, x);
        self.right = max(self.right, x);
        self.bot = min(self.bot, y);
        self.top = max(self.top, y);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::BBox;

    #[test]
    fn new_creates_empty_bounds() {
        let bbox = BBox::new();

        assert_eq!(bbox.top, i32::MIN);
        assert_eq!(bbox.right, i32::MIN);
        assert_eq!(bbox.bot, i32::MAX);
        assert_eq!(bbox.left, i32::MAX);
    }

    #[test]
    fn clear_resets_bounds_to_empty() {
        let mut bbox = BBox::new();
        bbox.add_point(4, -3).add_point(-2, 7);
        bbox.clear();

        assert_eq!(bbox.left, i32::MAX);
        assert_eq!(bbox.right, i32::MIN);
        assert_eq!(bbox.bot, i32::MAX);
        assert_eq!(bbox.top, i32::MIN);
    }

    #[test]
    fn adding_points_expands_bounds_to_contain_them() {
        let mut bbox = BBox::new();

        bbox.add_point(4, -3);
        bbox.add_point(-2, 7);

        assert_eq!(bbox.left, -2);
        assert_eq!(bbox.right, 4);
        assert_eq!(bbox.bot, -3);
        assert_eq!(bbox.top, 7);
    }

    #[test]
    fn adding_a_box_expands_bounds_to_contain_it() {
        let mut bbox = BBox::new();
        bbox.add_point(4, -3);
        bbox.add_point(10, 2);

        let mut other = BBox::new();
        other.add_point(-2, -8);
        other.add_point(6, 12);

        bbox.add_box(&mut other);

        assert_eq!(bbox.left, -2);
        assert_eq!(bbox.right, 10);
        assert_eq!(bbox.bot, -8);
        assert_eq!(bbox.top, 12);
    }
}
