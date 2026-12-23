use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use phf::phf_map;
use crate::ambadash::core::*;
use crate::vector2i::Vector2i;

static CHAR_MAP: phf::Map<char, ObjectKind> = phf_map! {
    '@' => ObjectKind::Player,
    'O' => ObjectKind::Rock,
    'k' => ObjectKind::Key,
    'c' => ObjectKind::Gem,
    '.' => ObjectKind::Dirt,
    '#' => ObjectKind::Wall,
    '=' => ObjectKind::Barrier,
    'E' => ObjectKind::Exit,
};

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    UnexpectedEOF{line: usize},
    InvalidHeader,
    InvalidChar{ch: char, line: usize, col: usize}
}

#[allow(dead_code)]
pub struct AmbadashMap {
    pub title: String,
    pub author: String,
    pub keys: i32,
    pub data: Vec<(Vector2i, ObjectKind)>
}

pub fn load_map(path: &Path) -> Result<AmbadashMap, Error> {
    let mut data: Vec<(Vector2i, ObjectKind)> = Vec::new();

    let file = File::open(&path)?;
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    let header = lines.next().ok_or(Error::UnexpectedEOF{line: 0})??;
    if header != "----AMBADASH----" {
        return Err(Error::InvalidHeader);
    }

    let title = lines.next().ok_or(Error::UnexpectedEOF{line: 1})??;
    let author = lines.next().ok_or(Error::UnexpectedEOF{line: 2})??;
    let mut keys = 0;
    lines.next();
    for (y, line) in lines.enumerate() {
        for (x, c) in line?.chars().enumerate() {
            if c == ' ' {continue;}
            let kind = CHAR_MAP.get(&c)
                .ok_or(Error::InvalidChar { ch: c, line: y, col: x })?;
            if *kind == ObjectKind::Key {
                keys += 1;
            }
            data.push((Vector2i::new(x as i32, y as i32), *kind));
        }
    }

    Ok(AmbadashMap { 
        title: title, 
        author: author, 
        data: data,
        keys: keys
    })

}

impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}