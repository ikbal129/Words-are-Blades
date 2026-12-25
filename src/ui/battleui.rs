use ratatui::{Frame, layout::{Constraint, Layout, Rect}, style::{Color, Style, Stylize}, text::{Line, Span}, widgets::{Block, Gauge, List, ListItem, Paragraph}};

use crate::{battle::Battle, crchar::Characters, utils::entity::Monster};

impl Battle {
    pub fn render_header(&mut self, frame: &mut Frame, area: Rect) {
        let sep = Span::styled(" | ", Style::new().fg(Color::DarkGray).bold());
        let line = Line::from(vec![
            "Words are Blades".fg(Color::Cyan).bold(),
            sep,
            Span::raw("Battle Mode")
        ]);

        let block = Block::bordered().border_type(ratatui::widgets::BorderType::Rounded);
        frame.render_widget(Paragraph::new(line).block(block), area);
    }

    pub fn render_main(&mut self, frame: &mut Frame, area: Rect, character: &Characters, enemys: &Monster) {
        let [top, center, bottom] = Layout::vertical([
            Constraint::Length(4),
            Constraint::Fill(1),
            Constraint::Length(3)
        ]).areas(area);

        //hp pemain dan lawan
        let [player, _gap, enemy] = Layout::horizontal([
            Constraint::Percentage(45),
            Constraint::Percentage(10),
            Constraint::Percentage(45)
        ]).areas(top);

        //-- Pemain Hp -- //
        let p_hp = character.hp as u16;
        let p_block = Block::bordered().border_type(ratatui::widgets::BorderType::Rounded).title(format!(" {} ", self.player.clone().unwrap().name));
        let p_gauge = Gauge::default()
            .gauge_style(Style::new().fg(Color::Green).bg(Color::DarkGray))
            .label(Span::styled(
                format!("{p_hp}"), Style::new().fg(Color::White).bold())
            )
            .percent(p_hp)
            .block(p_block);
            
        frame.render_widget(p_gauge, player);
        
        //-- Enemy Hp -- //
        let e_hp = enemys.hp as u16;
        let e_percent = (e_hp / e_hp) * 100; //modifikasi nanti
        let e_block = Block::bordered().border_type(ratatui::widgets::BorderType::Rounded).title(format!(" {} ", self.enemy.clone().unwrap().name));
        let e_gauge = Gauge::default()
            .gauge_style(Style::new().fg(Color::Red).bg(Color::DarkGray))
            .percent(e_percent)
            .label(Span::styled(enemys.hp.to_string(), Style::new().fg(Color::White).bold()))
            .block(e_block);

        frame.render_widget(e_gauge, enemy);

        //skills - details
        let [skill_area, details] = Layout::horizontal([
            Constraint::Percentage(30),
            Constraint::Percentage(70)
        ]).areas(center);
        let skills_block = Block::bordered()
            .border_type(ratatui::widgets::BorderType::Rounded);
        let skills: Vec<ListItem> = character.skills.iter().map(|data| ListItem::new(data.name.clone())).collect();

        let list = List::new(skills)
            .block(skills_block)
            .highlight_style(Style::new().fg(Color::Cyan).bold())
            .highlight_symbol(">> ");

        frame.render_stateful_widget(list, skill_area, &mut self.skills_state);

        //details
        let details_block = Block::bordered().border_type(ratatui::widgets::BorderType::Rounded);
        let line = vec![
            Line::from(self.details_text.clone()),
            Line::from(""),
            Line::from(format!("Damage : {}", self.player.clone().unwrap().skills[self.skills_index].damage)),
            Line::from(format!("Remaining uses : {}", self.player.clone().unwrap().skills[self.skills_index].remaining_uses))
        ];
        frame.render_widget(Paragraph::new(line).block(details_block), details);
    }
}