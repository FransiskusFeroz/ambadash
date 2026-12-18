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

#[allow(dead_code)]
pub struct AmbadashMap {
    pub title: String,
    pub author: String,
    pub keys: i32,
    pub data: Vec<(Vector2i, ObjectKind)>
}

pub fn load_map(path: &Path) -> AmbadashMap {
    let mut data: Vec<(Vector2i, ObjectKind)> = Vec::new();

    let file = File::open(&path).expect(&format!("failed to open file {}", &path.display()));
    let reader = BufReader::new(file);
    let mut lines = reader.lines();
    if lines.next().unwrap().unwrap() != "----AMBADASH----" {
        panic!()
    }

    let title = lines.next().unwrap().unwrap();
    let author = lines.next().unwrap().unwrap();
    let mut keys = 0;
    lines.next();
    for (y, line) in lines.enumerate() {
        for (x, c) in line.unwrap().chars().enumerate() {
            if c == ' ' {continue;}
            let kind = CHAR_MAP.get(&c).expect(&format!("invalid character: {}", c));
            if *kind == ObjectKind::Key {
                keys += 1;
            }
            data.push((Vector2i::new(x as i32, y as i32), *kind));
        }
    }

    AmbadashMap { 
        title: title, 
        author: author, 
        data: data,
        keys: keys
    }

}