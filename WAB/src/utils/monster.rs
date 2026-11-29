use crate::app::Difficulty;
use rand::{seq::SliceRandom};
use std::fs;
use serde::{Deserialize};

#[derive(Deserialize, Debug, Clone)]
pub struct Monster {
    pub name: String,
    pub hp: u32,
    pub gold_per_hit: u32,
    pub description: String
}

#[derive(Deserialize, Debug)]
pub struct EnemyDifficulty {
    easy: Vec<Monster>,
    normal: Vec<Monster>,
    hard: Vec<Monster>
}

pub fn create_monster(diff: &Difficulty) -> Monster {
    //read monster data
    let datas = fs::read_to_string("monster.json").unwrap();
    let json: EnemyDifficulty = serde_json::from_str(&datas).unwrap();

    let mut rng = rand::thread_rng();
    let selected_list = match diff {
        Difficulty::Easy => json.easy,
        Difficulty::Normal => json.normal,
        Difficulty::Hard => json.hard
    };

    let enemy = selected_list.choose(&mut rng).unwrap().clone();
    enemy
}