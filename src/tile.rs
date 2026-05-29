
#[derive(Debug, Default, Clone, Copy)]
#[repr(u8)]
pub enum Type {
    #[default]
    Empty,
    RightLeaningMirror,
    LeftLeaningMirror,
    VerticalSplitter,
    HorizontalSplitter
}

impl Type {
    #[inline]
    pub fn new(ch: char) -> Option<Self> {
        match ch {
            '.' => Some(Type::Empty),
            '/' => Some(Type::RightLeaningMirror),
            '\\' => Some(Type::LeftLeaningMirror),
            '|' => Some(Type::VerticalSplitter),
            '-' => Some(Type::HorizontalSplitter),
            _ => None
        }
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
pub enum Direction {
    Left = 0x1,
    Right = 0x2,
    Up = 0x4,
    Down = 0x8,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Visitors(u8);

impl Visitors {
    #[inline(always)]
    pub fn has_been_visited_from(self, direction: Direction) -> bool {
        0 != (self.0 & direction as u8)
    }

    #[inline(always)]
    pub fn mark_as_visited(&mut self, direction: Direction) {
        self.0 |= direction as u8
    }

    #[inline(always)]
    pub fn get(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct Tile {
    pub r#type: Type,
    pub visitors: Visitors
}