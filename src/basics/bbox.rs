use std::cmp::max;
use std::cmp::min;

pub struct BBox {
    top: i32,
    bot: i32,
    left: i32,
    right: i32,
}

impl BBox {
    pub fn clear(self: &mut BBox) -> &mut BBox {
        self.top = i32::MIN;
        self.right = i32::MIN;
        self.left = i32::MAX;
        self.bot = i32::MAX;
        self
    }

    pub fn add_box(self: &mut BBox, other: &mut BBox) -> &mut BBox {
        self.left = min(self.left, other.left);
        self.right = max(self.right, other.right);
        self.bot = min(self.bot, other.bot);
        self.top = max(self.top, other.top);
        self
    }

    pub fn add_point(self: &mut BBox, x: i32, y: i32) -> &mut BBox {
        self.left = min(self.left, x);
        self.right = max(self.right, x);
        self.bot = min(self.bot, y);
        self.top = max(self.top, y);
        self
    }
}
