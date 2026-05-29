
use std::{collections::VecDeque, str::FromStr};
use super::tile::*;

#[derive(Debug, Clone)]
pub struct Contraption {
    size: usize,
    tiles: Box<[Tile]>
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseContraptionError {
    InvalidChar {
        ch: char, 
        line: usize
    },
    NotSquare {
        x: usize,
        y: usize
    },
    SizeMismatch {
        expected: usize,
        found: usize,
        line: usize
    },
    Empty
}

impl std::error::Error for ParseContraptionError {}

impl std::fmt::Display for ParseContraptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::InvalidChar { ch, line } => write!(
                f,
                "Invalid character \'{ch}\' found at line {line}"
            ),
            Self::NotSquare { x, y } => write!(
                f,
                "Provided layout is not a square: {x}x{y}"
            ),
            Self::SizeMismatch { expected, found, line } => write!(
                f,
                "Layout has differing widths. Expected {expected}, found {found} at line {line}."
            ),
            Self::Empty => write!(
                f,
                "Layout is empty."
            )
        }
    }
}

impl FromStr for Contraption {
    type Err = ParseContraptionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines();

        let (width, mut data) = match lines.next() {
            Some(line) => {
                let mut data = Vec::<Tile>::with_capacity(s.len() / line.len());
                for ch in line.chars() {
                    let r#type = Type::new(ch)
                        .ok_or(Self::Err::InvalidChar { ch, line: 1 })?;
                    
                    data.push(Tile{ r#type, ..Default::default()});
                }
                (line.len(), data)
            },
            None => return Err(Self::Err::Empty),
        };

        let mut height = 1;
        for line in lines {
            if width != line.len() {
                return Err(Self::Err::SizeMismatch { expected: width, found: line.len(), line: height + 1 })
            }

            for ch in line.chars() {
                let r#type = Type::new(ch)
                    .ok_or(Self::Err::InvalidChar { ch, line: height + 1 })?;
            
                data.push(Tile { r#type, ..Default::default() });
            }

            height += 1;
        }

        match width == height {
            true => Ok(Self{size: width, tiles: data.into_boxed_slice()}),
            false => Err(Self::Err::NotSquare { x: width, y: height }),
        }
    }
}

impl std::fmt::Display for Contraption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut data = String::with_capacity((self.size * self.size) + self.size);

        for y in 0..self.size {
            for x in 0..self.size {
                data.push(match self.tiles[y * self.size + x].visitors.get() {
                    0 => '.',
                    _ => '#',
                })
            }
            data.push('\n');
        }
        write!(f, "{data}")
    }
}

impl Contraption {
    pub fn launch_beam(&mut self, x: usize, y: usize, direction: Direction) {
        let mut queue = VecDeque::<((usize, usize), Direction)>::with_capacity((self.size * self.size) << 2);
        queue.push_back(((x, y), direction));

        while let Some(((x, y), direction)) = queue.pop_front() {
            let tile = &mut self.tiles[y * self.size + x];

            if tile.visitors.has_been_visited_from(direction) {
                continue;
            }
            tile.visitors.mark_as_visited(direction);

            let direction = match (tile.r#type, direction) {
                (Type::Empty, x) => x,
                
                (Type::RightLeaningMirror, Direction::Left) => Direction::Down,
                (Type::RightLeaningMirror, Direction::Down) => Direction::Left,
                (Type::RightLeaningMirror, Direction::Up) => Direction::Right,
                (Type::RightLeaningMirror, Direction::Right) => Direction::Up,

                (Type::LeftLeaningMirror, Direction::Left) => Direction::Up,
                (Type::LeftLeaningMirror, Direction::Down) => Direction::Right,
                (Type::LeftLeaningMirror, Direction::Up) => Direction::Left,
                (Type::LeftLeaningMirror, Direction::Right) => Direction::Down,
                
                (Type::VerticalSplitter, Direction::Left | Direction::Right) => {
                    if 0 != y {
                        queue.push_back(((x, y - 1), Direction::Up));
                    }
                    if self.size - 1 != y {
                        queue.push_back(((x, y + 1), Direction::Down));
                    }
                    continue;
                },
                (Type::VerticalSplitter, x) => x,
                
                (Type::HorizontalSplitter, Direction::Down | Direction::Up) => {
                    if 0 != x {
                        queue.push_back(((x - 1, y), Direction::Left));
                    }
                    if self.size - 1 != x {
                        queue.push_back(((x + 1, y), Direction::Right));
                    }
                    continue;
                },
                (Type::HorizontalSplitter, x) => x,
            };

            queue.push_back(match direction {
                Direction::Left => {
                    if 0 != x { 
                        ((x - 1, y), direction) 
                    } 
                    else { continue; }
                },
                Direction::Down => {
                    if self.size - 1 != y { 
                        ((x, y + 1), direction) 
                    } 
                    else { continue; }
                },
                Direction::Up => {
                    if 0 != y { 
                        ((x, y - 1), direction) 
                    } 
                    else { continue; }
                },
                Direction::Right => {
                    if self.size - 1 != x { 
                        ((x + 1, y), direction) 
                    } 
                    else { continue; }
                }
            });
        }
    }
}