use std::time::{Duration, Instant};

use ratatui::{Frame, crossterm::event::{KeyEvent, KeyEventKind, KeyCode}, layout::{Constraint, Layout}, widgets::ListState};
use crate::utils::arrow;
use crate::{crchar::Characters, utils::entity::Monster};

#[derive(PartialEq)]
pub enum BattleStatus {
    Attack,
    Pending,
    End
}

pub struct Battle {
    pub player: Option<Characters>,
    pub enemy: Option<Monster>,
    pub skills_state: ListState,
    pub skills_list: Vec<String>,
    pub skills_index: usize,
    pub details_text: String,
    pub status: BattleStatus,
    pub enemy_max: u32,
    pub player_max: u32,
    pub enemy_turn_at: Option<Instant>,
    pub extra_turns: u32
}

impl Battle {
    pub fn new() -> Self {
        Self {
            player: None,
            enemy: None,
            skills_state: ListState::default(),
            skills_list: vec![],
            skills_index: 0,
            details_text: "".to_string(),
            status: BattleStatus::Attack,
            enemy_max: 1,
            player_max: 1,
            enemy_turn_at: None,
            extra_turns: 0
        }
    }

    pub fn update(&mut self) {
    if self.status != BattleStatus::Pending {
        return;
    }

    if let Some(target_time) = self.enemy_turn_at {
        if Instant::now() >= target_time {
            let enemy_dmg: u32 = 25;
            if let Some(player) = &mut self.player {
                if player.hp <= enemy_dmg {
                    player.hp = 0;
                    self.status = BattleStatus::End;
                } else {
                    player.hp = player.hp.saturating_sub(enemy_dmg);
                    self.status = BattleStatus::Attack;
                }
            }
            self.enemy_turn_at = None;
        }
    }
}

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.kind != KeyEventKind::Press {
            return false;
        }

        match key.code {
            KeyCode::Esc => true,
            KeyCode::Down => {
                let new_index = arrow::next(self.skills_list.clone(), self.skills_index);
                self.skills_state.select(Some(new_index));
                self.skills_index = new_index;
                self.details_text = self.player.clone().unwrap().skills[self.skills_index].description.clone();
                false
            }
            KeyCode::Up => {
                let new_index = arrow::prev(self.skills_list.clone(), self.skills_index);
                self.skills_state.select(Some(new_index));
                self.skills_index = new_index;
                self.details_text = self.player.clone().unwrap().skills[self.skills_index].description.clone();
                false
            }
            KeyCode::Enter => {
                if self.status == BattleStatus::Attack {
                    if let (Some(player), Some(enemy)) = (&mut self.player, &mut self.enemy) {
                        if let Some(skill) = player.skills.get_mut(self.skills_index) {
                            if skill.remaining_uses == 0 {
                                return false;
                            }

                            skill.remaining_uses -= 1;

                            if enemy.hp <= skill.damage {
                                enemy.hp = 0;
                                self.extra_turns = 0;
                                self.status = BattleStatus::End;
                            } else {
                                enemy.hp = enemy.hp.saturating_sub(skill.damage);

                                // Jika skill ini memberikan duration serangan tambahan (sesuaikan field di struct skill kamu)
                                let added_duration = skill.duration; // ganti ke `skill.duration` jika bertipe u32
                                if added_duration > 0 {
                                    self.extra_turns = self.extra_turns.saturating_add(added_duration);
                                    self.status = BattleStatus::Attack;
                                } else if self.extra_turns > 0 {
                                    self.extra_turns -= 1;
                                    if self.extra_turns == 0 {
                                        self.status = BattleStatus::Pending;
                                        self.enemy_turn_at = Some(Instant::now() + Duration::from_secs(2));
                                    } else {
                                        self.status = BattleStatus::Attack;
                                    }
                                } else {
                                    self.status = BattleStatus::Pending;
                                    self.enemy_turn_at = Some(Instant::now() + Duration::from_secs(2));
                                }
                            }
                        }
                    }
                }

                false
            }
            _ => {false}
        }
    }

    pub fn render(&mut self, frame: &mut Frame, character: &Characters, enemy: &Monster) {
        if self.player.is_none() || self.enemy.is_none() {
            self.player = Some(character.clone());
            self.enemy = Some(enemy.clone());
            self.player_max = character.hp;
            self.enemy_max = enemy.hp;
        }
        self.skills_list = character.skills.iter().map(|data| data.name.clone()).collect();
        self.skills_state.select(Some(self.skills_index));
        self.details_text = character.skills[self.skills_index].description.clone();
        let [header, main, status] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3)
        ]).areas(frame.area());

        self.render_header(frame, header);
        if let (Some(player), Some(enemy)) = (self.player.clone(), self.enemy.clone()) {
            self.render_main(frame, main, &player, &enemy);
        }
        self.render_status(frame, status);
    }
}