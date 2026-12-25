use ratatui::{Frame, crossterm::event::{KeyEvent, KeyEventKind, KeyCode}, layout::{Constraint, Layout}, widgets::ListState};
use crate::utils::arrow;
use crate::{crchar::Characters, utils::entity::Monster};

pub struct Battle {
    pub player: Option<Characters>,
    pub enemy: Option<Monster>,
    pub skills_state: ListState,
    pub skills_list: Vec<String>,
    pub skills_index: usize,
    pub details_text: String
}

impl Battle {
    pub fn new() -> Self {
        Self {
            player: None,
            enemy: None,
            skills_state: ListState::default(),
            skills_list: vec![],
            skills_index: 0,
            details_text: "".to_string()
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
            _ => {false}
        }
    }

    pub fn render(&mut self, frame: &mut Frame, character: &Characters, enemy: &Monster) {
        self.player = Some(character.clone());
        self.enemy = Some(enemy.clone());
        self.skills_list = character.skills.iter().map(|data| data.name.clone()).collect();
        self.skills_state.select(Some(self.skills_index));
        self.details_text = character.skills[self.skills_index].description.clone();
        let [header, main, guide] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(3)
        ]).areas(frame.area());

        self.render_header(frame, header);
        if let (Some(player), Some(enemy)) = (self.player.clone(), self.enemy.clone()) {
            self.render_main(frame, main, &player, &enemy);
        }
    }
}