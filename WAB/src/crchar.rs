//create your character
use ratatui::{Frame, crossterm::event::{KeyCode, KeyEvent, KeyEventKind}, layout::{Constraint, Layout, Rect}, text::Line, widgets::{Block, BorderType::{self, Rounded}, Paragraph}};
use crate::{app::CharType, utils::monster::Monster};
#[derive(PartialEq)]
enum Steps {
    Input,
    Skills
}

pub struct Characters {
    name: String,
    hp: u32,
    skills: Vec<String>,
    char_type: CharType,
}

pub struct CrChar {
    name: String,
    input_buffer: String,
    step: Steps
}

impl CrChar {
    pub fn new() -> Self {
        Self {
            name: "".to_string(),
            input_buffer: "".to_string(),
            step: Steps::Input,
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> (bool, Option<Characters>){
        if key.kind != KeyEventKind::Press {
            return (false, None);
        }

        if self.step == Steps::Input {
            match key.code {
                KeyCode::Char(q) => {
                    self.input_buffer.push(q);
                    (false, None)
                },
                KeyCode::Esc => {
                    (true, None)
                }
                KeyCode::Enter => {
                    self.step = Steps::Skills;
                    self.name = self.input_buffer.clone();
                    (false, None)
                }
                KeyCode::Backspace => {
                    self.input_buffer.pop();
                    (false, None)
                }
                _ => {
                    (false, None)
                }
            }
        }
        else {
            match key.code {
                KeyCode::Esc => self.step = Steps::Input,
                _ => {}
            }
            (false, None)
        }

    }

    pub fn render(&mut self, frame: &mut Frame, enemy: &Monster) {
        let [name, enemy_stats, skill, guide] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(6),
            Constraint::Fill(1),
            Constraint::Length(3)
        ]).areas(frame.area());

        self.render_name(frame, name);
        self.render_enemy_stats(frame, enemy_stats, enemy);
        self.render_skills(frame, skill);
    }

    fn render_name(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .title(" Name ")
            .border_type(BorderType::Rounded);
        
        frame.render_widget(Paragraph::new(self.input_buffer.clone()).block(block), area);
    }

    fn render_enemy_stats(&mut self, frame: &mut Frame, area: Rect, enemy: &Monster) {
        let block = Block::bordered()
            .title(" Monster Stats ")
            .border_type(BorderType::Rounded);
        let enemy_stats = vec![
            Line::from(format!("Monster Name  : {}", enemy.name)),
            Line::from(format!("HP            : {}", enemy.hp)),
            Line::from(format!("Gold Earned   : {}", enemy.gold_per_hit)),
            Line::from(format!("Description   : {}", enemy.description)),
            ];
        
        frame.render_widget(Paragraph::new(enemy_stats).block(block), area);
    }

    fn render_skills(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .title(" Skills ")
            .border_type(Rounded);

        frame.render_widget(block, area);
    }
}

//lanjutkan membuat enemy dan dikirim ke crchar.rs ini