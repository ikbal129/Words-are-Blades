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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SkillCategory {
    PhysicalAttack,
    MagicalAttack,
    TacticalEffect
}

#[derive(Debug, Clone)]
pub struct PlayerSkill {
    pub name: String,
    pub damage: u32,
    pub remaining_uses: u32,
    pub category: SkillCategory,
    pub description: String,
    pub duration: u32
}

#[derive(Debug, Clone)]
pub struct Characters {
    pub name: String,
    pub hp: u32,
    pub skills: Vec<PlayerSkill>,
    pub char_type: CharType,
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
    item_index: usize,
    selected_damage: u64,
    type_selected: Vec<String>,
    status_message: String,
    character: Characters,
    selected_categories: [bool; 3]
}

impl CrChar {
    fn skill_type_names() -> Vec<String> {
        vec![
            "Physical Attack".to_string(),
            "Magical Attack".to_string(),
            "Tactical Effect".to_string()
        ]
    }

    pub fn new() -> Self {
        Self {
            name: "".to_string(),
            input_buffer: "".to_string(),
            step: Steps::Input,
            skill_step: SkillSteps::SkillType,
            type_state: ListState::default(),
            type_index: 0,
            type_list: Self::skill_type_names(),
            all_skills: load_skills(), //dapatkan semua skill
            skills_list: vec!["".to_string()],
            item_state: ListState::default(),
            item_index: 0,
            selected_damage: 0,
            type_selected: vec![],
            status_message: String::new(),
            character: Characters { name: "".to_string(), hp: 0, skills: vec![], char_type: CharType::Fighter },
            selected_categories: [false; 3]
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent, enemy: &Monster) -> (bool, Option<Characters>){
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
                    self.character.name = self.name.clone();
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
                        self.status_message.clear();
                    } else {
                        self.item_index = prev(self.skills_list.clone(), self.item_index);
                        self.item_state.select(Some(self.item_index));
                    }
                }
                KeyCode::Down => {
                    if self.skill_step == SkillSteps::SkillType {
                        self.type_index = next(self.type_list.clone(), self.type_index);
                        self.type_state.select(Some(self.type_index));
                        self.status_message.clear();
                    } else {
                        self.item_index = next(self.skills_list.clone(), self.item_index);
                        self.item_state.select(Some(self.item_index));
                    }
                }
                KeyCode::Enter => {
                    if self.skill_step == SkillSteps::SkillType {
                        if self.type_index < self.selected_categories.len() && self.selected_categories[self.type_index] {
                            return (false, None);
                        }

                        self.skill_step = SkillSteps::SkillItem;
                        self.skills_list = self.get_string_name(); //dapatkan skill sesuai tipe
                        self.item_index = 0;
                    } else if self.skill_step == SkillSteps::SkillItem {
                        let damage = match self.type_index {
                            0 => self.all_skills.physical_attack[self.item_index].damage,
                            1 => self.all_skills.magical_attack[self.item_index].damage,
                            _ => self.all_skills.tactical_effect[self.item_index].damage
                        };

                        //creating player skill self.character
                        match self.type_index {
                            0 => {
                                let value = self.all_skills.physical_attack[self.item_index].clone();
                                let skill = PlayerSkill {
                                    name: value.name,
                                    damage: value.damage,
                                    remaining_uses: 3,
                                    category: SkillCategory::PhysicalAttack,
                                    description: value.description,
                                    duration: 0
                                };

                                self.character.skills.push(skill);
                            }
                            1 => {
                                let value = self.all_skills.magical_attack[self.item_index].clone();
                                let skill = PlayerSkill {
                                    name: value.name,
                                    damage: value.damage,
                                    remaining_uses: 3,
                                    category: SkillCategory::MagicalAttack,
                                    description: value.description,
                                    duration: 0
                                };

                                self.character.skills.push(skill);
                            }
                            _ => {
                                let value = self.all_skills.tactical_effect[self.item_index].clone();
                                let skill = PlayerSkill {
                                    name: value.name,
                                    damage: value.damage,
                                    remaining_uses: 3,
                                    category: SkillCategory::TacticalEffect,
                                    description: value.description,
                                    duration: value.duration
                                };
    
                                self.character.skills.push(skill);

                            }
                        }

                        if self.type_index < self.selected_categories.len() {
                            self.selected_categories[self.type_index] = true;
                        }
                        self.type_selected.push(self.type_list[self.type_index].clone());
                        let is_last_skill_type = self.type_selected.len() >= 3;
                        self.selected_damage += u64::from(damage);
                        self.skill_step = SkillSteps::SkillType;
                        self.type_list[self.type_index].push_str(" [✔ ]");
                        self.type_index = 0;

                        if is_last_skill_type {
                            let total_damage = self.selected_damage * 3;
                            if total_damage < u64::from(enemy.hp) {
                                self.type_list = Self::skill_type_names();
                                self.type_state.select(Some(0));
                                self.selected_damage = 0;
                                self.status_message = format!(
                                    "Damage kurang ({total_damage}/{} setelah 3 serangan). Pilih ulang skill.",
                                    enemy.hp
                                );
                                self.type_selected = vec![];
                                self.character.skills.clear();
                                self.selected_categories = [false; 3]
                            } else {
                                return (false, Some(self.character.clone()));
                            }
                        }
                    }
                }
                _ => {}
            }
            (false, None)
        }

    }
    
    pub fn render(&mut self, frame: &mut Frame, enemy: &Monster, char_type: &CharType) {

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

        //characters
        self.character.char_type = char_type.clone();
        self.character.hp = 100;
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
        //separate type and detail
        let [types, detail] = Layout::vertical([
            Constraint::Length(6),
            Constraint::Fill(1)
        ]).areas(area);

        //type
        let color = if self.step == Steps::Input {Color::White} else {Color::Cyan};
        let title = if self.status_message.is_empty() {
            " Skills ".to_string()
        } else {
            format!(" {} ", self.status_message)
        };
        let skill_block = Block::bordered()
            .title(title)
            .border_type(Rounded);
        let items: Vec<ListItem> = self.type_list
            .iter()
            .map(|item| ListItem::new(item.to_string()))
            .collect();
        let type_list = List::new(items)
            .block(skill_block)
            .highlight_style(Style::new().fg(color).bold())
            .highlight_symbol(">> ");

        frame.render_stateful_widget(type_list, types, &mut self.type_state);

        //detailed
        let detailed_type_block = Block::bordered()
            .title(" Detail ")
            .border_type(Rounded);

        let teks = match self.type_index {
            0 => "1. Physical Attack (Serangan Fisik)
- Penjelasan: Kategori skill yang berfokus sepenuhnya pada kekuatan otot mentah, ketajaman senjata, dan hantaman fisik langsung ke
target. Serangan jenis ini menghasilkan damage dasar yang sangat stabil, tangguh, dan sangat diandalkan untuk menembus pertahanan 
awal musuh tanpa memerlukan energi magis.

- Karakteristik: Memiliki daya pukul yang konsisten dan bergantung langsung pada ketepatan eksekusi tebakan atau tusukan.

- Contoh Skill & Data:
  * Slash (Damage: 35) - Tebasan bilah tajam yang memberikan robekan langsung pada musuh.
  * Heavy Smash (Damage: 45) - Hantaman berat bertenaga besar yang memecah konsentrasi target.
  * Piercing Thrust (Damage: 30) - Tusukan presisi tinggi yang dirancang untuk merobek armor pertahanan.".to_string(),
            1 => "2. Magical Attack (Serangan Sihir)
- Penjelasan: Kategori skill yang memanipulasi elemen alam dan energi mistis (seperti kobaran api, sambaran petir, atau kekuatan
kegelapan) untuk menghancurkan musuh dari jarak jauh.

- Karakteristik: Menawarkan potensi damage tertinggi yang sangat efektif untuk menembus HP musuh-musuh elit atau bos yang tebal.

- Contoh Skill & Data:
  * Flame Burst (Damage: 40) - Semburan api magis yang membakar sekujur tubuh target.
  * Lightning Strike (Damage: 50) - Sambaran petir dahsyat yang turun langsung dari langit.
  * Shadow Ball (Damage: 38) - Bola energi kutukan gelap yang menyerap energi kehidupan lawan.".to_string(),
            _ => "3. Tactical Effect (Efek Taktis)
- Penjelasan: Kategori utilitas yang berfokus pada pengaturan tempo pertempuran, penguatan mental, manipulasi medan laga, atau
penerapan efek buff/debuff. Meskipun memiliki damage dasar yang lebih kecil dibandingkan dua kategori sebelumnya, skill ini krusial
untuk memenuhi syarat kombo dan menyelamatkan alur pertempuran.

- Karakteristik: Berfokus pada utilitas pertempuran, efek taktis, dan buff/debuff dengan sedikit damage dasar untuk melengkapi
syarat kombo.

x- Contoh Skill & Data:
  * Battle Cry (Damage: 15) - Raungan semangat juang untuk memprovokasi dan menaikkan mental bertarung.
  * Paralyzing Curse (Damage: 20) - Kutukan pengendali yang memperlambat pergerakan musuh.
  * Tactical Shield (Damage: 10) - Sikap siaga penuh untuk mengaktifkan pertahanan berlapis sekaligus membaca celah musuh.".to_string(),
        };

        frame.render_widget(Paragraph::new(teks).block(detailed_type_block), detail);
    }

    fn skills_item(&mut self, frame: &mut Frame, area: Rect) {
        //separate the area
        let [items_rect, details] = Layout::horizontal([
            Constraint::Length(30),
            Constraint::Fill(1)
        ]).areas(area);

        //items list rendering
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

        frame.render_stateful_widget(skill_list, items_rect, &mut self.item_state);

        //detail items setup
        let detailed_block_items = Block::bordered()
            .title( "Detail" )
            .border_type(Rounded);

        let teks = match self.type_index {
            0 => {
                let name = self.all_skills.physical_attack[self.item_index].name.clone();
                let damage = self.all_skills.physical_attack[self.item_index].damage.to_string();
                let description = self.all_skills.physical_attack[self.item_index].description.clone();
                
                let get_detail = buat_detail(vec![name, damage, description]);
                get_detail
            }
            1 => {
                let name = self.all_skills.magical_attack[self.item_index].name.clone();
                let damage = self.all_skills.magical_attack[self.item_index].damage.to_string();
                let description = self.all_skills.magical_attack[self.item_index].description.clone();

                let get_detail = buat_detail(vec![name, damage, description]);
                get_detail
            }
            _ => {
                let name = self.all_skills.tactical_effect[self.item_index].name.clone();
                let damage = self.all_skills.tactical_effect[self.item_index].damage.to_string();
                let description = self.all_skills.tactical_effect[self.item_index].description.clone();
    
                let get_detail = buat_detail(vec![name, damage, description]);
                get_detail
            }
        };

        frame.render_widget(Paragraph::new(teks).block(detailed_block_items), details);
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

fn buat_detail(skill: Vec<String>) -> Vec<Line<'static>> {
    let detail = vec![
        Line::from(format!("Nama Kemampuan : {}", skill[0])),
        Line::from(format!("Damage         : {}Hp", skill[1])),
        Line::from(format!("Deksripsi      : {}", skill[2])),
    ];

    detail
}