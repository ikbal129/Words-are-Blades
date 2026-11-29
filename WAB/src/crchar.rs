//create your character
use ratatui::{Frame, crossterm::event::{KeyCode, KeyEvent, KeyEventKind}, layout::{Alignment, Constraint, Layout, Rect}, style::{Color, Style}, text::{Line, Span}, widgets::{Block, BorderType::{self, Rounded}, List, ListItem, ListState, Paragraph}};
use crate::{app::CharType, utils::{arrow::{next, prev}, entity::{Monster, SkillsCategory, load_skills}}};
#[derive(PartialEq)]
enum Steps {
    Input,
    Skills
}

#[derive(PartialEq)]
enum SkillSteps {
    SkillType,
    SkillItem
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
    step: Steps,
    skill_step: SkillSteps,
    type_state: ListState,
    type_index: usize,
    type_list: Vec<String>,
    all_skills: SkillsCategory,
    skills_list: Vec<String>,
    item_state: ListState,
    item_index: usize
}

impl CrChar {
    pub fn new() -> Self {
        Self {
            name: "".to_string(),
            input_buffer: "".to_string(),
            step: Steps::Input,
            skill_step: SkillSteps::SkillType,
            type_state: ListState::default(),
            type_index: 0,
            type_list: vec!["Physical Attack".to_string(), "Magical Attack".to_string(), "Tactical Effect".to_string()],
            all_skills: load_skills(),
            skills_list: vec!["".to_string()],
            item_state: ListState::default(),
            item_index: 0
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
                KeyCode::Esc => {
                    if self.skill_step == SkillSteps::SkillItem {
                        self.skill_step = SkillSteps::SkillType
                    } else {
                        self.step = Steps::Input
                    }
                },
                KeyCode::Up => {
                    if self.skill_step == SkillSteps::SkillType {
                        self.type_index = prev(self.type_list.clone(), self.type_index);
                        self.type_state.select(Some(self.type_index));
                    } else {
                        self.item_index = prev(self.skills_list.clone(), self.item_index);
                        self.item_state.select(Some(self.item_index));
                    }
                }
                KeyCode::Down => {
                    if self.skill_step == SkillSteps::SkillType {
                        self.type_index = next(self.type_list.clone(), self.type_index);
                        self.type_state.select(Some(self.type_index));
                    } else {
                        self.item_index = next(self.skills_list.clone(), self.item_index);
                        self.item_state.select(Some(self.item_index));
                    }
                }
                KeyCode::Enter => {
                    if self.skill_step == SkillSteps::SkillType {
                        self.skill_step = SkillSteps::SkillItem;
                        self.skills_list = self.get_string_name();
                        self.item_index = 0;
                    }
                }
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
        
        self.type_state.select(Some(self.type_index));
        self.item_state.select(Some(self.item_index));
        self.render_name(frame, name);
        self.render_enemy_stats(frame, enemy_stats, enemy);
        self.render_skills(frame, skill);
        self.render_guide(frame, guide);
    }

    fn render_name(&mut self, frame: &mut Frame, area: Rect) {
        let color = if self.step == Steps::Input {Color::Cyan} else {Color::White};
        let block = Block::bordered()
            .title(" Name ")
            .border_type(BorderType::Rounded);
        let line = Line::from(vec![
            Span::raw(self.input_buffer.clone()),
            Span::styled(" <", Style::new().fg(color).bold())
        ]);
        frame.render_widget(Paragraph::new(line).block(block), area);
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
        if self.skill_step == SkillSteps::SkillType {
            self.skills_type(frame, area);
        } else {
            self.skills_item(frame, area);
        }
    }

    fn skills_type(&mut self, frame: &mut Frame, area: Rect) {
        let color = if self.step == Steps::Input {Color::White} else {Color::Cyan};
        let skill_block = Block::bordered()
            .title(" Skills ")
            .border_type(Rounded);
        let items: Vec<ListItem> = self.type_list
            .iter()
            .map(|item| ListItem::new(item.to_string()))
            .collect();
        let type_list = List::new(items)
            .block(skill_block)
            .highlight_style(Style::new().fg(color).bold())
            .highlight_symbol(">> ");

        frame.render_stateful_widget(type_list, area, &mut self.type_state);
    }

    fn skills_item(&mut self, frame: &mut Frame, area: Rect) {
        let item_block = Block::bordered()
            .title(" Skills ")
            .border_type(Rounded);
        let items: Vec<ListItem> = self.skills_list
            .iter()
            .map(|item| ListItem::new(item.to_string()))
            .collect();

        let skill_list = List::new(items)
            .block(item_block)
            .highlight_style(Style::new().fg(Color::Cyan).bold())
            .highlight_symbol(">> ");

        frame.render_stateful_widget(skill_list, area, &mut self.item_state);
    }

    fn render_guide(&mut self, frame: &mut Frame, area: Rect) {
        let [left, center, right] = Layout::horizontal([
            Constraint::Percentage(33),
            Constraint::Percentage(34),
            Constraint::Percentage(33)
        ]).areas(area);

        let text = ["[Up/Down] to Select", "[Esc] to Return", "[Enter] to Confirm"];
        frame.render_widget(Paragraph::new(text[0]).alignment(Alignment::Left), left);
        frame.render_widget(Paragraph::new(text[1]).alignment(Alignment::Center), center);
        frame.render_widget(Paragraph::new(text[2]).alignment(Alignment::Right), right);
    }

    fn get_string_name(&self) -> Vec<String> {
        match self.type_index {
            0 => self.all_skills.physical_attack.iter().map(|item| item.name.to_string()).collect(),
            1 => self.all_skills.magical_attack.iter().map(|item| item.name.to_string()).collect(),
            _ => self.all_skills.tactical_effect.iter().map(|item| item.name.to_string()).collect()
        }
    }
}