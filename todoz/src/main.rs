use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::{self, Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Borders, Paragraph, Widget},
};
use std::io;

struct App {
    conn: libtodoz::Connection,
    exit: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            conn: libtodoz::Connection::open()?,
            exit: false,
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let bold_border = Style::default().add_modifier(ratatui::style::Modifier::BOLD);

        let block = Block::bordered().border_style(bold_border).title(" Todoz ");

        let inner = block.inner(area);
        block.render(area, buf);

        let layout = Layout::horizontal([Constraint::Percentage(25), Constraint::Percentage(75)]);
        let [left_area, right_area] = layout.areas(inner);

        // contruct the left area (the lists panel)
        let lists_panel = Block::bordered().title(" Lists ").border_style(bold_border);
        lists_panel.render(left_area, buf);

        // contruct the right area (the tasks panel)
        let tasks_panel = Block::bordered().title(" Tasks ").border_style(bold_border);
        tasks_panel.render(right_area, buf);
    }
}

fn main() -> Result<()> {
    let mut app = App::new()?;
    ratatui::run(|terminal| app.run(terminal))?;
    Ok(())
}
