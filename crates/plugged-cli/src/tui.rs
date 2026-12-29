// SPDX-License-Identifier: AGPL-3.0-or-later

//! `plugged tui`: the devices, issues and ports of this computer in a
//! terminal, for servers and SSH (SPECIFICATION.md F50, DESIGN.md ›
//! Terminal). It only looks: no key changes anything on the computer.
//!
//! It draws when a key is pressed, the terminal is resized or a new snapshot
//! arrives, and sleeps otherwise.

use crate::{data, live, speed};
use plugged_core::{Device, Issue, Port, Severity, Snapshot};
use ratatui::{
    Frame,
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Clear, Paragraph, Row, Table, TableState},
};
use std::{io::IsTerminal, sync::mpsc};

// The terminal's own palette, so its theme decides (DESIGN.md › Terminal).
const OK: Color = Color::Green;
const WARN: Color = Color::Yellow;
const BAD: Color = Color::Red;
const ACCENT: Color = Color::Cyan;

/// From this width the details sit beside the list.
const WIDE: u16 = 100;
/// Rows that Page Up and Page Down move.
const PAGE: isize = 10;

const HELP: &[(&str, &str)] = &[
    ("↑ ↓  j k", "Move, or scroll the details"),
    ("PgUp PgDn", "Move by ten"),
    ("Home End", "First, last"),
    ("Tab  1 2 3", "Devices, Issues, Ports"),
    ("Enter", "Open the details"),
    ("Esc", "Close, or clear the filter"),
    ("/", "Filter, for example: bus:usb is:slow"),
    ("a", "Show or hide virtual devices"),
    ("F5  r", "Scan again"),
    ("q  Ctrl+C", "Quit"),
];

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Devices,
    Issues,
    Ports,
}

const TABS: [Tab; 3] = [Tab::Devices, Tab::Issues, Tab::Ports];

/// The selected row: found again by its key after a rescan or a filter.
#[derive(Clone, Default)]
struct Selected {
    row: usize,
    key: String,
}

enum Msg {
    Input(Event),
    /// `None`: the reading thread is gone.
    Read(Option<Box<Snapshot>>),
    InputGone,
}

#[derive(Debug, PartialEq)]
enum Do {
    Nothing,
    Rescan,
    Quit,
}

struct App {
    history: live::History,
    issues: Vec<Issue>,
    tab: Tab,
    selected: [Selected; 3],
    filter: String,
    typing: bool,
    all: bool,
    /// The details fill the window.
    open: bool,
    scroll: usize,
    help: bool,
    scanning: bool,
    live: bool,
}

impl App {
    fn new(live: bool) -> App {
        App {
            history: live::History::new(live::now()),
            issues: Vec::new(),
            tab: Tab::Devices,
            selected: Default::default(),
            filter: String::new(),
            typing: false,
            all: false,
            open: false,
            scroll: 0,
            help: false,
            scanning: true,
            live,
        }
    }

    fn read(&mut self, snap: Snapshot) {
        self.history.apply(snap, live::now());
        self.issues = self.history.issues();
        self.scanning = false;
        self.find_selected();
    }

    fn devices(&self) -> Vec<&Device> {
        let Some(snap) = &self.history.snap else {
            return Vec::new();
        };
        data::filtered(snap, &self.issues, &self.filter, self.all)
    }

    fn shown_issues(&self) -> Vec<&Issue> {
        if self.filter.trim().is_empty() {
            return self.issues.iter().collect();
        }
        let devices = self.devices();
        self.issues
            .iter()
            .filter(|i| devices.iter().any(|d| d.id == i.device))
            .collect()
    }

    /// With a filter: ports holding a device it keeps, or named by it.
    fn ports(&self) -> Vec<&Port> {
        let Some(snap) = &self.history.snap else {
            return Vec::new();
        };
        let filter = self.filter.trim().to_lowercase();
        if filter.is_empty() {
            return snap.ports.iter().collect();
        }
        let devices = self.devices();
        snap.ports
            .iter()
            .filter(|p| {
                p.name.to_lowercase().contains(&filter)
                    || devices.iter().any(|d| d.port.as_ref() == Some(&p.id))
            })
            .collect()
    }

    /// What tells the rows of the current tab apart, in order.
    fn keys(&self) -> Vec<String> {
        match self.tab {
            Tab::Devices => self.devices().iter().map(|d| d.id.clone()).collect(),
            Tab::Issues => self
                .shown_issues()
                .iter()
                .map(|i| format!("{:?} {} {}", i.kind, i.device, i.title))
                .collect(),
            Tab::Ports => self.ports().iter().map(|p| p.id.clone()).collect(),
        }
    }

    fn row(&self) -> usize {
        self.selected[self.tab as usize].row
    }

    fn select(&mut self, row: usize) {
        let keys = self.keys();
        let row = row.min(keys.len().saturating_sub(1));
        let key = keys.get(row).cloned().unwrap_or_default();
        let s = &mut self.selected[self.tab as usize];
        if s.key != key {
            self.scroll = 0;
        }
        *s = Selected { row, key };
    }

    /// The rows changed: stay on the same one, or near where it was.
    fn find_selected(&mut self) {
        let s = self.selected[self.tab as usize].clone();
        let at = self.keys().iter().position(|k| *k == s.key);
        if at.is_none() && self.open {
            // What was open is gone: don't show another device in its place.
            self.open = false;
        }
        self.select(at.unwrap_or(s.row));
    }

    fn step(&mut self, by: isize) {
        if self.open {
            // Drawing stops it at the end of the text.
            self.scroll = self.scroll.saturating_add_signed(by);
        } else {
            self.select(self.row().saturating_add_signed(by));
        }
    }

    fn go(&mut self, tab: Tab) {
        self.tab = tab;
        self.open = false;
        self.scroll = 0;
        self.find_selected();
    }

    fn key(&mut self, k: KeyEvent) -> Do {
        if k.kind == KeyEventKind::Release {
            return Do::Nothing;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && matches!(k.code, KeyCode::Char('c')) {
            return Do::Quit;
        }
        if self.help {
            self.help = false;
            return Do::Nothing;
        }
        match k.code {
            KeyCode::Down => self.step(1),
            KeyCode::Up => self.step(-1),
            KeyCode::PageDown => self.step(PAGE),
            KeyCode::PageUp => self.step(-PAGE),
            KeyCode::F(5) => {
                self.scanning = true;
                return Do::Rescan;
            }
            _ if self.typing => match k.code {
                KeyCode::Enter => self.typing = false,
                KeyCode::Esc => {
                    self.typing = false;
                    self.set_filter(String::new());
                }
                KeyCode::Backspace => {
                    let mut f = self.filter.clone();
                    f.pop();
                    self.set_filter(f);
                }
                KeyCode::Char(c) if !ctrl => {
                    let f = format!("{}{c}", self.filter);
                    self.set_filter(f);
                }
                _ => {}
            },
            KeyCode::Esc if self.open => self.open = false,
            KeyCode::Esc => self.set_filter(String::new()),
            KeyCode::Enter => {
                self.scroll = 0;
                self.open = !self.open && !self.keys().is_empty();
            }
            KeyCode::Home => self.step(isize::MIN),
            KeyCode::End => self.step(isize::MAX),
            KeyCode::Tab | KeyCode::Right => self.go(TABS[(self.tab as usize + 1) % 3]),
            KeyCode::BackTab | KeyCode::Left => self.go(TABS[(self.tab as usize + 2) % 3]),
            KeyCode::Char(_) if ctrl => {}
            KeyCode::Char(c) => match c {
                'q' => return Do::Quit,
                'j' => self.step(1),
                'k' => self.step(-1),
                '1' => self.go(Tab::Devices),
                '2' => self.go(Tab::Issues),
                '3' => self.go(Tab::Ports),
                '/' => {
                    self.open = false;
                    self.typing = true;
                }
                '?' => self.help = true,
                'a' => {
                    self.all = !self.all;
                    self.find_selected();
                }
                'r' => {
                    self.scanning = true;
                    return Do::Rescan;
                }
                _ => {}
            },
            _ => {}
        }
        Do::Nothing
    }

    fn set_filter(&mut self, f: String) {
        self.filter = f;
        self.find_selected();
    }

    fn draw(&mut self, f: &mut Frame) {
        let area = f.area();
        if area.width < 30 || area.height < 7 {
            f.render_widget("Plugged needs a larger window.", area);
            return;
        }
        let [top, tabs, body, foot] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(area);
        self.draw_top(f, top);
        self.draw_tabs(f, tabs);
        if self.open {
            self.draw_details(f, body);
        } else if area.width >= WIDE {
            let [list, side] =
                Layout::horizontal([Constraint::Percentage(64), Constraint::Percentage(36)])
                    .areas(body);
            self.draw_list(f, list);
            self.draw_details(f, side);
        } else {
            self.draw_list(f, body);
        }
        self.draw_foot(f, foot);
        if self.help {
            draw_help(f, area);
        }
    }

    fn draw_top(&self, f: &mut Frame, area: Rect) {
        let state = if self.scanning {
            "Scanning… ".dim()
        } else if self.live {
            "Live ".fg(OK)
        } else {
            "F5 to scan again ".dim()
        };
        let [left, right] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(state.width() as u16)])
                .areas(area);
        let mut line = vec![" Plugged".bold().fg(ACCENT)];
        if let Some(snap) = &self.history.snap {
            let linked = snap.connected().filter(|d| d.running.is_some());
            let (mut links, mut full) = (0, 0);
            for d in linked {
                links += 1;
                full += usize::from(!d.is_slow());
            }
            line.push(format!("  {full} of {links} links at full speed").into());
        }
        f.render_widget(Line::from(line), left);
        f.render_widget(state, right);
    }

    fn draw_tabs(&self, f: &mut Frame, area: Rect) {
        let counts = [
            ("Devices", self.devices().len()),
            ("Issues", self.shown_issues().len()),
            ("Ports", self.ports().len()),
        ];
        let mut line = Vec::new();
        for (i, (name, n)) in counts.iter().enumerate() {
            let text = format!(" {} {name} {n} ", i + 1);
            line.push(if TABS[i] == self.tab {
                text.bold().reversed()
            } else {
                text.into()
            });
            line.push(" ".into());
        }
        f.render_widget(Line::from(line), area);
    }

    fn draw_list(&self, f: &mut Frame, area: Rect) {
        // Inside the border.
        let w = usize::from(area.width.saturating_sub(2));
        let Some(snap) = &self.history.snap else {
            return empty(f, area, "Reading the devices…");
        };
        let keys = self.keys();
        if keys.is_empty() {
            return empty(
                f,
                area,
                match self.tab {
                    _ if !self.filter.trim().is_empty() => {
                        "Nothing matches the filter. Esc clears it."
                    }
                    Tab::Issues => "No issues found.",
                    Tab::Devices => "No devices found.",
                    Tab::Ports => "This system doesn't list its ports.",
                },
            );
        }
        // Columns are cut to fit here, with an ellipsis: rows never wrap.
        let (head, rows, widths): (Vec<&str>, Vec<Row>, Vec<usize>) = match self.tab {
            Tab::Devices => {
                let widths = columns(w, &[12, 12, 12, 10], 2);
                let rows = self.devices().into_iter().map(|d| {
                    let (word, color) = status(d, &self.issues);
                    let cells = [
                        d.name.clone(),
                        d.bus_short(),
                        speed(d.running),
                        speed(d.capable),
                        word.into(),
                    ];
                    let mut cells = fitted(cells, &widths);
                    if let Some(c) = color {
                        cells[4] = cells[4].clone().fg(c);
                    }
                    let row = Row::new(cells);
                    if d.hidden || !d.connected {
                        row.dim()
                    } else {
                        row
                    }
                });
                let rows = rows.collect();
                (
                    vec!["Device", "Bus", "Running at", "Capable of", "Status"],
                    rows,
                    widths,
                )
            }
            Tab::Issues => {
                let widths = vec![9.min(w), w.saturating_sub(10)];
                let rows = self.shown_issues().into_iter().map(|i| {
                    let (word, color) = severity(i.severity);
                    let mut cells = fitted([word.into(), i.title.clone()], &widths);
                    cells[0] = cells[0].clone().fg(color);
                    Row::new(cells)
                });
                (vec!["Severity", "Issue"], rows.collect(), widths)
            }
            Tab::Ports => {
                let widths = columns(w, &[24, 13], 1);
                let rows = self.ports().into_iter().map(|p| {
                    let on: Vec<_> = snap.on_port(&p.id).map(|d| d.name.as_str()).collect();
                    let cells = [p.name.clone(), on.join(", "), speed(p.capable)];
                    Row::new(fitted(cells, &widths))
                });
                (
                    vec!["Port", "Plugged in", "Capable of"],
                    rows.collect(),
                    widths,
                )
            }
        };
        let table = Table::new(rows, widths.iter().map(|w| Constraint::Length(*w as u16)))
            .header(Row::new(head).dim())
            .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED))
            .block(Block::bordered().dim_border());
        let mut state = TableState::default().with_selected(Some(self.row()));
        f.render_stateful_widget(table, area, &mut state);
    }

    fn draw_details(&mut self, f: &mut Frame, area: Rect) {
        let width = usize::from(area.width.saturating_sub(4));
        let mut lines = self.details(width);
        let last = lines
            .len()
            .saturating_sub(usize::from(area.height.saturating_sub(2)));
        self.scroll = if self.open { self.scroll.min(last) } else { 0 };
        let title = if last > self.scroll {
            if self.open {
                " Details · ↓ more "
            } else {
                " Details · Enter for all "
            }
        } else {
            " Details "
        };
        lines.drain(..self.scroll);
        let block = Block::bordered()
            .title(title)
            .padding(ratatui::widgets::Padding::horizontal(1))
            .dim_border();
        f.render_widget(Paragraph::new(lines).block(block), area);
    }

    fn details(&self, w: usize) -> Vec<Line<'static>> {
        let Some(snap) = &self.history.snap else {
            return Vec::new();
        };
        let row = self.row();
        match self.tab {
            Tab::Devices => match self.devices().get(row) {
                Some(d) => device(d, snap, &self.issues, w),
                None => Vec::new(),
            },
            Tab::Issues => match self.shown_issues().get(row) {
                Some(i) => {
                    let mut out = Vec::new();
                    issue(i, w, &mut out);
                    if let Some(d) = snap.device(&i.device) {
                        out.push(Line::default());
                        out.extend(device(d, snap, &[], w));
                    }
                    out
                }
                None => Vec::new(),
            },
            Tab::Ports => match self.ports().get(row) {
                Some(p) => {
                    let mut out = text(&p.name, w, Style::new().bold());
                    fact("Type", &p.spec, w, &mut out);
                    fact("Capable of", &speed(p.capable), w, &mut out);
                    let mut any = false;
                    for d in snap.on_port(&p.id) {
                        any = true;
                        out.push(Line::default());
                        out.extend(device(d, snap, &self.issues, w));
                    }
                    if !any {
                        out.push(Line::default());
                        out.push("Nothing plugged in".dim().into());
                    }
                    out
                }
                None => Vec::new(),
            },
        }
    }

    fn draw_foot(&self, f: &mut Frame, area: Rect) {
        if self.typing || !self.filter.is_empty() {
            let hint = if self.typing {
                "Enter keep  Esc clear "
            } else {
                "/ edit  Esc clear "
            };
            let [left, right] =
                Layout::horizontal([Constraint::Min(0), Constraint::Length(hint.len() as u16)])
                    .areas(area);
            let room = usize::from(left.width).saturating_sub(10);
            // The end of a long filter is the part being typed.
            let mut shown = self.filter.clone();
            while width(&shown) > room {
                shown.remove(0);
            }
            let line = format!(" Filter: {shown}");
            if self.typing {
                f.set_cursor_position((left.x + width(&line) as u16, left.y));
            }
            f.render_widget(line, left);
            f.render_widget(hint.dim(), right);
            return;
        }
        let keys = if self.open {
            " ↑↓ scroll  Esc back  q quit"
        } else if area.width >= 70 {
            " ↑↓ move  Tab next list  Enter details  / filter  F5 scan  ? help  q quit"
        } else {
            " Enter details  ? help  q quit"
        };
        f.render_widget(keys.dim(), area);
    }
}

trait DimBorder {
    fn dim_border(self) -> Self;
}

impl DimBorder for Block<'_> {
    fn dim_border(self) -> Self {
        self.border_style(Style::new().dim())
    }
}

/// A status always has a word; the colour only helps to find it.
fn status(d: &Device, issues: &[Issue]) -> (&'static str, Option<Color>) {
    if !d.connected {
        return ("Off", None);
    }
    if !d.has_driver {
        return ("No driver", Some(BAD));
    }
    if d.problem != 0 {
        return ("Problem", Some(BAD));
    }
    if d.is_slow() {
        return ("Slow", Some(WARN));
    }
    match issues
        .iter()
        .filter(|i| i.device == d.id)
        .map(|i| i.severity)
        .min()
    {
        Some(Severity::Bad) => ("Problem", Some(BAD)),
        Some(Severity::Warn) => ("Check", Some(WARN)),
        _ if d.running.is_some() => ("Full speed", Some(OK)),
        _ => ("", None),
    }
}

fn severity(s: Severity) -> (&'static str, Color) {
    match s {
        Severity::Bad => ("Problem", BAD),
        Severity::Warn => ("Warning", WARN),
        Severity::Info => ("Note", ACCENT),
    }
}

fn width(s: &str) -> usize {
    Span::raw(s).width()
}

/// Cut to `w` cells, with an ellipsis; control characters never get through.
fn fit(s: &str, w: usize) -> String {
    let s = live::clean(s);
    if width(&s) <= w {
        return s;
    }
    let mut out = String::new();
    for c in s.chars() {
        out.push(c);
        if width(&out) >= w {
            out.pop();
            break;
        }
    }
    if w > 0 {
        out.push('…');
    }
    out
}

fn fitted<const N: usize>(cells: [String; N], widths: &[usize]) -> Vec<Span<'static>> {
    cells
        .iter()
        .zip(widths)
        .map(|(c, w)| Span::raw(fit(c, *w)))
        .collect()
}

/// Column widths: the first takes what the `fixed` ones leave. When that's
/// too little to read, columns go one by one, starting at `drop` (counted
/// among the fixed ones), then from the front.
fn columns(w: usize, fixed: &[usize], drop: usize) -> Vec<usize> {
    let mut fixed = fixed.to_vec();
    let order = std::iter::once(drop).chain(0..fixed.len());
    let left = |f: &[usize]| {
        let used: usize = f.iter().filter(|c| **c > 0).sum();
        // One space between columns; a dropped one still has its space.
        w.saturating_sub(used + f.len())
    };
    for i in order {
        if left(&fixed) >= 18 {
            break;
        }
        fixed[i] = 0;
    }
    let first = left(&fixed);
    std::iter::once(first).chain(fixed).collect()
}

/// Words wrapped to `w` cells; a longer word is broken.
fn wrap(s: &str, w: usize) -> Vec<String> {
    let w = w.max(1);
    let mut out = Vec::new();
    let mut line = String::new();
    for word in live::clean(&s.replace('\n', " ")).split_whitespace() {
        if !line.is_empty() && width(&line) + 1 + width(word) > w {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        for c in word.chars() {
            if !line.is_empty() && width(&line) + width(&c.to_string()) > w {
                out.push(std::mem::take(&mut line));
            }
            line.push(c);
        }
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

fn text(s: &str, w: usize, style: Style) -> Vec<Line<'static>> {
    wrap(s, w)
        .into_iter()
        .map(|l| Line::styled(l, style))
        .collect()
}

/// "Running at  5 Gbps", the value wrapped beside its label.
fn fact(label: &str, value: &str, w: usize, out: &mut Vec<Line<'static>>) {
    const LABEL: usize = 12;
    for (i, part) in wrap(value, w.saturating_sub(LABEL)).into_iter().enumerate() {
        let l = fit(if i == 0 { label } else { "" }, LABEL - 1);
        let pad = " ".repeat(LABEL - width(&l));
        out.push(Line::from(vec![l.dim(), pad.into(), part.into()]));
    }
}

fn issue(i: &Issue, w: usize, out: &mut Vec<Line<'static>>) {
    let (word, color) = severity(i.severity);
    out.extend(text(
        &format!("{word}: {}", i.title),
        w,
        Style::new().fg(color),
    ));
    out.extend(text(&i.advice, w, Style::new()));
}

fn device(d: &Device, snap: &Snapshot, issues: &[Issue], w: usize) -> Vec<Line<'static>> {
    let mut out = text(&d.name, w, Style::new().bold());
    for i in issues.iter().filter(|i| i.device == d.id) {
        out.push(Line::default());
        issue(i, w, &mut out);
    }
    for n in plugged_core::notes(d) {
        out.push(Line::default());
        out.extend(text(&n, w, Style::new().dim()));
    }
    out.push(Line::default());
    let port = d.port.as_deref().and_then(|p| snap.port(p));
    let ids = d
        .vendor_id
        .zip(d.product_id)
        .map(|(v, p)| format!("{v:04X}:{p:04X}"));
    let driver = d.driver.as_ref().map(|d| {
        [&d.service, &d.version, &d.provider]
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ")
    });
    for (label, value) in [
        ("Running at", d.running.map(|s| s.short())),
        ("Capable of", d.capable.map(|s| s.short())),
        ("Bus", Some(d.bus_label.clone())),
        ("Port", port.map(|p| p.name.clone())),
        ("Slot", d.slot.clone()),
        ("Maker", d.manufacturer.clone()),
        ("Hardware ID", ids),
        ("Driver", driver),
        ("Problem", (d.problem != 0).then(|| d.problem.to_string())),
        ("Battery", d.battery.map(|b| format!("{b} %"))),
        ("Polling", d.polling_hz.map(|h| format!("{h} Hz"))),
        ("Power", d.power_ma.map(|m| format!("{m} mA"))),
    ] {
        if let Some(v) = value {
            fact(label, &v, w, &mut out);
        }
    }
    for (k, v) in &d.extra {
        fact(k, v, w, &mut out);
    }
    fact("Handle", &d.handle(), w, &mut out);
    out
}

fn empty(f: &mut Frame, area: Rect, message: &str) {
    let block = Block::bordered().dim_border();
    let inner = block.inner(area);
    f.render_widget(block, area);
    let lines = text(message, usize::from(inner.width), Style::new().dim());
    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_help(f: &mut Frame, area: Rect) {
    let mut lines: Vec<Line> = HELP
        .iter()
        .map(|(k, what)| Line::from(vec![format!(" {k:<11}").fg(ACCENT), Span::raw(*what)]))
        .collect();
    lines.push(Line::default());
    lines.push(" Plugged only looks: nothing here changes".dim().into());
    lines.push(" this computer. Any key closes this.".dim().into());
    let area = area.centered(Constraint::Max(54), Constraint::Max(lines.len() as u16 + 2));
    f.render_widget(Clear, area);
    f.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(" Keys ")),
        area,
    );
}

pub fn run() -> u8 {
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!("plugged tui needs a terminal. For scripts: plugged list, plugged watch --json.");
        return 2;
    }
    // Also restores the terminal if something panics.
    let mut terminal = match ratatui::try_init() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Couldn't use this terminal: {e}");
            return 1;
        }
    };
    let (tx, rx) = mpsc::channel();
    let input = tx.clone();
    std::thread::spawn(move || {
        while let Ok(e) = event::read() {
            if input.send(Msg::Input(e)).is_err() {
                return;
            }
        }
        let _ = input.send(Msg::InputGone);
    });
    let feed = live::Feed::start(move |s| tx.send(Msg::Read(s.map(Box::new))).is_ok());
    let mut app = App::new(feed.live);
    let result = loop {
        if let Err(e) = terminal.draw(|f| app.draw(f)) {
            break Err(format!("Couldn't draw: {e}"));
        }
        match rx.recv() {
            Ok(Msg::Input(Event::Key(k))) => match app.key(k) {
                Do::Quit => break Ok(()),
                Do::Rescan => feed.rescan(),
                Do::Nothing => {}
            },
            // A resize: drawing again is all it needs.
            Ok(Msg::Input(_)) => {}
            Ok(Msg::Read(Some(snap))) => app.read(*snap),
            Ok(Msg::Read(None)) => {
                break Err("Plugged couldn't go on reading the devices.".to_string());
            }
            // The terminal was closed.
            Ok(Msg::InputGone) | Err(_) => break Ok(()),
        }
    };
    ratatui::restore();
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live::tests::{drive, snap};
    use plugged_core::{Bus, Kind};
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(app: &mut App, w: u16, h: u16) -> String {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| app.draw(f)).unwrap();
        t.backend().to_string()
    }

    fn press(app: &mut App, keys: &[KeyCode]) -> Do {
        let mut last = Do::Nothing;
        for k in keys {
            last = app.key(KeyEvent::new(*k, KeyModifiers::NONE));
        }
        last
    }

    fn typed(s: &str) -> Vec<KeyCode> {
        s.chars().map(KeyCode::Char).collect()
    }

    fn other(name: &str) -> Device {
        let mut d = Device::new(name, name, Kind::Keyboard, Bus::Usb);
        d.has_driver = true;
        d.connected = true;
        d
    }

    fn app() -> App {
        let mut a = App::new(true);
        a.read(snap(vec![other("Alpha"), drive(), other("Zulu")]));
        a
    }

    #[test]
    fn lists_devices_with_their_speeds_and_a_status_word() {
        let s = screen(&mut app(), 90, 20);
        for want in [
            "Samsung T7",
            "480 Mbps",
            "10 Gbps",
            "Slow",
            "1 Devices 3",
            "Live",
        ] {
            assert!(s.contains(want), "{want} in\n{s}");
        }
        assert!(!s.contains("Details"), "{s}");
    }

    #[test]
    fn details_sit_beside_the_list_when_wide_and_open_with_enter() {
        let mut a = app();
        press(&mut a, &[KeyCode::Down]);
        let s = screen(&mut a, 130, 30);
        assert!(s.contains("Details") && s.contains("Port 3"), "{s}");
        assert!(!s.contains("SERIAL123"), "{s}");
        press(&mut a, &[KeyCode::Enter]);
        let s = screen(&mut a, 60, 30);
        assert!(s.contains("Hardware") || s.contains("Handle"), "{s}");
        press(&mut a, &[KeyCode::Esc]);
        assert!(!screen(&mut a, 60, 30).contains("Details"));
    }

    #[test]
    fn filters_as_the_list_command_does() {
        let mut a = app();
        press(&mut a, &[KeyCode::Char('/')]);
        // Letters that are shortcuts are text here.
        press(&mut a, &typed("is:slow"));
        assert_eq!(a.devices().len(), 1);
        press(&mut a, &[KeyCode::Enter]);
        assert!(screen(&mut a, 80, 20).contains("Filter: is:slow"));
        press(&mut a, &[KeyCode::Char('3')]);
        assert_eq!(a.ports().len(), 1);
        press(&mut a, &[KeyCode::Char('/')]);
        press(&mut a, &typed(" nothing"));
        assert!(screen(&mut a, 80, 20).contains("Nothing matches the filter"));
        press(&mut a, &[KeyCode::Esc]);
        assert!(a.filter.is_empty() && !a.typing);
    }

    #[test]
    fn the_selection_follows_its_device() {
        let mut a = app();
        press(&mut a, &[KeyCode::Down]);
        a.read(snap(vec![other("New"), other("Alpha"), drive()]));
        assert_eq!(a.devices()[a.row()].name, "Samsung T7");
        // Open, then unplugged: the details close instead of changing.
        press(&mut a, &[KeyCode::Enter]);
        assert!(a.open);
        a.read(snap(vec![other("New")]));
        assert!(!a.open);
        assert_eq!(a.row(), 0);
        a.read(snap(vec![]));
        assert!(screen(&mut a, 80, 20).contains("No devices found."));
        assert_eq!(press(&mut a, &[KeyCode::Down, KeyCode::Enter]), Do::Nothing);
    }

    #[test]
    fn issues_and_ports() {
        let mut a = app();
        press(&mut a, &[KeyCode::Tab]);
        let s = screen(&mut a, 120, 24);
        assert!(s.contains("Samsung T7"), "{s}");
        assert!(s.contains("Warning") || s.contains("Problem"), "{s}");
        press(&mut a, &[KeyCode::Tab]);
        assert!(screen(&mut a, 120, 24).contains("Plugged in"));
        press(&mut a, &[KeyCode::Tab, KeyCode::BackTab]);
        assert!(a.tab == Tab::Ports);
    }

    #[test]
    fn scrolling_stops_at_the_end() {
        let mut a = app();
        press(&mut a, &[KeyCode::Down, KeyCode::Enter, KeyCode::End]);
        let s = screen(&mut a, 60, 12);
        assert!(s.contains("Handle"), "{s}");
        let end = a.scroll;
        assert!(end > 0);
        press(&mut a, &[KeyCode::Up]);
        assert_eq!(a.scroll, end - 1);
        press(&mut a, &[KeyCode::Home]);
        assert_eq!(a.scroll, 0);
    }

    #[test]
    fn keys_that_leave_or_scan() {
        let mut a = app();
        assert_eq!(press(&mut a, &[KeyCode::F(5)]), Do::Rescan);
        assert!(screen(&mut a, 80, 20).contains("Scanning"));
        assert_eq!(press(&mut a, &[KeyCode::Char('q')]), Do::Quit);
        press(&mut a, &[KeyCode::Char('?')]);
        assert!(screen(&mut a, 80, 24).contains("Any key closes this"));
        assert_eq!(press(&mut a, &[KeyCode::Char('q')]), Do::Nothing);
        press(&mut a, &[KeyCode::Char('/')]);
        assert_eq!(press(&mut a, &[KeyCode::Char('q')]), Do::Nothing);
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(a.key(ctrl_c), Do::Quit);
        let mut up = KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE);
        up.kind = KeyEventKind::Release;
        a.key(up);
        assert!(a.typing, "a key let go does nothing");
    }

    #[test]
    fn draws_at_every_size_and_with_awkward_names() {
        let mut d = drive();
        d.name = "\u{1b}[31m外付けハードディスクドライブ very long name that goes on 👩‍💻".into();
        let mut a = App::new(false);
        assert!(screen(&mut a, 80, 20).contains("Reading the devices"));
        a.read(snap(vec![d]));
        a.filter = "外付け".repeat(20);
        a.typing = true;
        for step in 0..2 {
            for w in [1, 5, 29, 30, 40, 60, 80, 99, 100, 101, 200] {
                for h in [1, 3, 6, 7, 12, 40] {
                    for (tab, open, help) in [
                        (Tab::Devices, false, false),
                        (Tab::Devices, true, false),
                        (Tab::Issues, false, true),
                        (Tab::Ports, true, false),
                    ] {
                        (a.tab, a.open, a.help) = (tab, open, help);
                        assert!(!screen(&mut a, w, h).contains('\u{1b}'));
                    }
                }
            }
            if step == 0 {
                (a.filter, a.typing) = (String::new(), false);
            }
        }
    }

    #[test]
    fn text_fits() {
        assert_eq!(fit("Samsung T7", 7), "Samsun…");
        assert_eq!(fit("Samsung", 7), "Samsung");
        assert!(width(&fit("外付けハード", 7)) <= 7);
        assert_eq!(fit("abc", 0), "");
        assert_eq!(wrap("one two three", 7), ["one two", "three"]);
        assert_eq!(wrap("abcdefgh ij", 3), ["abc", "def", "gh", "ij"]);
        for w in 0..200 {
            let c = columns(w, &[12, 12, 12, 10], 2);
            assert!(c.iter().sum::<usize>() + 4 <= w.max(4), "{w}: {c:?}");
        }
    }
}
