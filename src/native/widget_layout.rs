//! Widget API 2: bounded native grid layouts and explicit actions/data bindings.
use crate::*;
use serde::{Deserialize, Serialize};
pub const CONTENT_WIDTH: f32 = 488.;
pub const CONTENT_HEIGHT: f32 = 164.;
fn one() -> u8 {
    1
}
fn two() -> u8 {
    2
}
fn gap() -> u8 {
    8
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ElementKind {
    #[default]
    Text,
    Metric,
    Button,
    Divider,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Binding {
    #[serde(rename = "clock.time")]
    Clock,
    #[serde(rename = "date.short")]
    Date,
    #[serde(rename = "tasks.pending")]
    Tasks,
    #[serde(rename = "water.today")]
    Water,
    #[serde(rename = "focus.remaining")]
    Focus,
    #[serde(rename = "media.title")]
    MediaTitle,
    #[serde(rename = "media.artist")]
    MediaArtist,
    #[serde(rename = "system.cpu")]
    Cpu,
    #[serde(rename = "system.ram")]
    Ram,
    #[serde(rename = "network.title")]
    NetworkTitle,
    #[serde(rename = "network.detail")]
    NetworkDetail,
}
impl Binding {
    pub const ALL: [Self; 11] = [
        Self::Clock,
        Self::Date,
        Self::Tasks,
        Self::Water,
        Self::Focus,
        Self::MediaTitle,
        Self::MediaArtist,
        Self::Cpu,
        Self::Ram,
        Self::NetworkTitle,
        Self::NetworkDetail,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Clock => "clock.time",
            Self::Date => "date.short",
            Self::Tasks => "tasks.pending",
            Self::Water => "water.today",
            Self::Focus => "focus.remaining",
            Self::MediaTitle => "media.title",
            Self::MediaArtist => "media.artist",
            Self::Cpu => "system.cpu",
            Self::Ram => "system.ram",
            Self::NetworkTitle => "network.title",
            Self::NetworkDetail => "network.detail",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Clock => "Current time",
            Self::Date => "Today's date",
            Self::Tasks => "Pending tasks",
            Self::Water => "Water today",
            Self::Focus => "Focus remaining",
            Self::MediaTitle => "Music title",
            Self::MediaArtist => "Music artist",
            Self::Cpu => "CPU usage",
            Self::Ram => "RAM usage",
            Self::NetworkTitle => "Network summary",
            Self::NetworkDetail => "Network details",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ElementAction {
    Website { url: String },
    Page { page: Page },
    MediaToggle,
    FocusToggle,
    Drink,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Page {
    Music,
    Focus,
    Water,
    Files,
    Tasks,
    Clipboard,
    Capture,
    System,
    Daily,
    Mixer,
    Marketplace,
}
impl Page {
    pub fn id(self) -> usize {
        match self {
            Self::Music => 0,
            Self::Focus => 1,
            Self::Water => 2,
            Self::Files => 3,
            Self::Tasks => 4,
            Self::Clipboard => 5,
            Self::Capture => 6,
            Self::System => 7,
            Self::Daily => 8,
            Self::Mixer => 9,
            Self::Marketplace => 10,
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Element {
    #[serde(rename = "type")]
    pub kind: ElementKind,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub binding: Option<Binding>,
    #[serde(default)]
    pub action: Option<ElementAction>,
    #[serde(default = "one")]
    pub span: u8,
    #[serde(default)]
    pub align: Align,
    #[serde(default)]
    pub title: bool,
}
impl Element {
    pub fn height(&self) -> f32 {
        match self.kind {
            ElementKind::Text => {
                if self.title {
                    32.
                } else {
                    24.
                }
            }
            ElementKind::Metric => 48.,
            ElementKind::Button => 30.,
            ElementKind::Divider => 10.,
        }
    }
    pub fn new(kind: ElementKind) -> Self {
        let mut element = Self {
            kind,
            span: 1,
            ..Self::default()
        };
        match kind {
            ElementKind::Text => element.text = "Hello, Luma".into(),
            ElementKind::Metric => {
                element.text = "Tasks".into();
                element.binding = Some(Binding::Tasks);
            }
            ElementKind::Button => {
                element.text = "Open music".into();
                element.action = Some(ElementAction::Page { page: Page::Music });
            }
            ElementKind::Divider => {}
        }
        element
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    #[serde(default = "two")]
    pub columns: u8,
    #[serde(default = "gap")]
    pub gap: u8,
    pub elements: Vec<Element>,
}
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
impl Layout {
    pub fn arrange(&self) -> (Vec<Placement>, f32) {
        let columns = self.columns.clamp(1, 3) as usize;
        let gap = self.gap.clamp(4, 16) as f32;
        let cell = (CONTENT_WIDTH - gap * (columns - 1) as f32) / columns as f32;
        let (mut col, mut y, mut row) = (0usize, 0f32, 0f32);
        let mut places = vec![];
        for element in &self.elements {
            let span = (element.span as usize).clamp(1, columns);
            if col + span > columns {
                y += row + gap;
                col = 0;
                row = 0.;
            }
            places.push(Placement {
                x: col as f32 * (cell + gap),
                y,
                width: cell * span as f32 + gap * (span - 1) as f32,
                height: element.height(),
            });
            row = row.max(element.height());
            col += span;
            if col == columns {
                y += row + gap;
                col = 0;
                row = 0.;
            }
        }
        let height = if col == 0 { (y - gap).max(0.) } else { y + row };
        (places, height)
    }
    pub fn validate(&self, kind: &widgets::Kind) -> Result<(), String> {
        if !(1..=3).contains(&self.columns)
            || !(4..=16).contains(&self.gap)
            || self.elements.is_empty()
            || self.elements.len() > 12
        {
            return Err("Layout needs 1–3 columns, 4–16 px gaps and 1–12 elements.".into());
        }
        for element in &self.elements {
            if element.span == 0 || element.span > self.columns {
                return Err("Element width must fit the layout's columns.".into());
            }
            if element.text.chars().count() > 120
                || element.value.chars().count() > 120
                || element
                    .text
                    .chars()
                    .chain(element.value.chars())
                    .any(char::is_control)
            {
                return Err("Element text must be plain text, up to 120 characters.".into());
            }
            if matches!(
                element.binding,
                Some(Binding::NetworkTitle | Binding::NetworkDetail)
            ) && !matches!(kind, widgets::Kind::Github | widgets::Kind::Website)
            {
                return Err("Network bindings need a GitHub or website widget.".into());
            }
            match element.kind {
                ElementKind::Text | ElementKind::Metric => {
                    if element.text.trim().is_empty() || element.action.is_some() {
                        return Err(
                            "Text and metric elements need a label and cannot run an action."
                                .into(),
                        );
                    }
                }
                ElementKind::Button => {
                    if element.text.trim().is_empty()
                        || element.text.chars().count() > 36
                        || element.action.is_none()
                        || element.binding.is_some()
                    {
                        return Err(
                            "Buttons need a label of at most 36 characters and an action.".into(),
                        );
                    }
                }
                ElementKind::Divider => {
                    if !element.text.is_empty()
                        || !element.value.is_empty()
                        || element.binding.is_some()
                        || element.action.is_some()
                    {
                        return Err("Dividers cannot contain text, data or actions.".into());
                    }
                }
            }
            if let Some(ElementAction::Website { url }) = &element.action {
                widgets::https(url)?;
            }
        }
        if self.arrange().1 > CONTENT_HEIGHT {
            return Err(
                "Layout is too tall. Remove an element or use more columns/smaller spans.".into(),
            );
        }
        Ok(())
    }
    pub fn starter() -> Self {
        Self {
            columns: 2,
            gap: 8,
            elements: vec![
                Element {
                    text: "My daily space".into(),
                    span: 2,
                    title: true,
                    ..Element::new(ElementKind::Text)
                },
                Element {
                    text: "Tasks left".into(),
                    ..Element::new(ElementKind::Metric)
                },
                Element {
                    text: "Time".into(),
                    binding: Some(Binding::Clock),
                    ..Element::new(ElementKind::Metric)
                },
                Element {
                    text: "Open tasks".into(),
                    action: Some(ElementAction::Page { page: Page::Tasks }),
                    ..Element::new(ElementKind::Button)
                },
                Element::new(ElementKind::Button),
            ],
        }
    }
    pub fn from_manifest(m: &widgets::Manifest) -> Self {
        if let Some(layout) = &m.layout {
            return layout.clone();
        }
        let mut layout = Self::starter();
        layout.elements[0].text = m.name.clone();
        match m.kind {
            widgets::Kind::Github | widgets::Kind::Website => {
                layout.elements = vec![
                    Element {
                        text: m.name.clone(),
                        span: 2,
                        title: true,
                        ..Element::new(ElementKind::Text)
                    },
                    Element {
                        text: "Status".into(),
                        binding: Some(Binding::NetworkTitle),
                        span: 2,
                        ..Element::new(ElementKind::Metric)
                    },
                    Element {
                        text: "Details".into(),
                        binding: Some(Binding::NetworkDetail),
                        span: 2,
                        ..Element::new(ElementKind::Text)
                    },
                    Element {
                        text: "Open website".into(),
                        action: Some(ElementAction::Website {
                            url: if m.kind == widgets::Kind::Github {
                                format!("https://github.com/{}", m.target)
                            } else {
                                m.target.clone()
                            },
                        }),
                        span: 2,
                        ..Element::new(ElementKind::Button)
                    },
                ];
            }
            widgets::Kind::Links => {
                layout.elements = vec![Element {
                    text: m.name.clone(),
                    span: 2,
                    title: true,
                    ..Element::new(ElementKind::Text)
                }];
                layout.elements.extend(m.links.iter().map(|link| Element {
                    text: link.label.clone(),
                    action: Some(ElementAction::Website {
                        url: link.url.clone(),
                    }),
                    ..Element::new(ElementKind::Button)
                }));
            }
            widgets::Kind::Music => {
                layout.elements[1] = Element {
                    text: "Music".into(),
                    binding: Some(Binding::MediaTitle),
                    span: 2,
                    ..Element::new(ElementKind::Metric)
                };
                layout.elements.remove(2);
                layout.elements[2] = Element {
                    text: "Play / pause".into(),
                    action: Some(ElementAction::MediaToggle),
                    ..Element::new(ElementKind::Button)
                };
            }
            _ => {}
        }
        layout
    }
}
pub fn value(a: &App, manifest: &widgets::Manifest, binding: Binding) -> String {
    match binding {
        Binding::Clock => Local::now().format("%H:%M").to_string(),
        Binding::Date => Local::now().format("%a %d %b").to_string(),
        Binding::Tasks => {
            if a.state.pages[4] {
                a.state
                    .todos
                    .iter()
                    .filter(|t| t.done_at.is_none())
                    .count()
                    .to_string()
            } else {
                "Disabled".into()
            }
        }
        Binding::Water => {
            if a.state.pages[2] {
                format!("{} ml", a.state.water_today())
            } else {
                "Disabled".into()
            }
        }
        Binding::Focus => {
            if a.state.pages[1] {
                format_time(a.focus.seconds())
            } else {
                "Disabled".into()
            }
        }
        Binding::MediaTitle => {
            if a.state.pages[0] {
                if a.media.available {
                    a.media.title.clone()
                } else {
                    "No music".into()
                }
            } else {
                "Disabled".into()
            }
        }
        Binding::MediaArtist => {
            if a.state.pages[0] {
                a.media.artist.clone()
            } else {
                "Disabled".into()
            }
        }
        Binding::Cpu => {
            if a.state.pages[7] {
                a.monitor
                    .cpu
                    .map(|v| format!("{v:.0}%"))
                    .unwrap_or("Unavailable".into())
            } else {
                "Disabled".into()
            }
        }
        Binding::Ram => {
            if a.state.pages[7] {
                a.monitor
                    .ram_percent
                    .map(|v| format!("{v:.0}%"))
                    .unwrap_or("Unavailable".into())
            } else {
                "Disabled".into()
            }
        }
        Binding::NetworkTitle | Binding::NetworkDetail => a
            .widgets
            .network_text(manifest, binding == Binding::NetworkDetail),
    }
}
/// The preview and page use this same layout pass; preview calls never add executable hits.
pub unsafe fn render(
    a: &mut App,
    r: &mut Renderer,
    m: &widgets::Manifest,
    layout: &Layout,
    x: f32,
    y: f32,
    scale: f32,
    selected: Option<usize>,
    preview: bool,
) {
    let (places, _) = layout.arrange();
    let clip = r.save();
    r.clip(r.ox + x, y, CONTENT_WIDTH * scale, CONTENT_HEIGHT * scale);
    for (index, (element, place)) in layout.elements.iter().zip(places).enumerate() {
        let (px, py, pw, ph) = (
            x + place.x * scale,
            y + place.y * scale,
            place.width * scale,
            place.height * scale,
        );
        let color = if element.title { WHITE } else { DIM };
        let content = element.binding.map(|b| value(a, m, b)).unwrap_or_else(|| {
            if element.kind == ElementKind::Metric {
                element.value.clone()
            } else {
                element.text.clone()
            }
        });
        let align_text =
            |r: &mut Renderer, text: &str, top: f32, size: f32, bold: bool, color: u32| {
                let text_x = match element.align {
                    Align::Left => px,
                    Align::Center => {
                        px + (pw - r.text_width(text, size * scale, bold).min(pw)) / 2.
                    }
                    Align::Right => px + pw - r.text_width(text, size * scale, bold).min(pw),
                };
                r.text(text, text_x, top, pw, size * scale, bold, color);
            };
        match element.kind {
            ElementKind::Text => align_text(
                r,
                &content,
                py,
                if element.title { 19. } else { 11. },
                element.title,
                color,
            ),
            ElementKind::Metric => {
                align_text(r, &element.text, py, 9., false, DIM);
                align_text(r, &content, py + 16. * scale, 21., true, MINT);
            }
            ElementKind::Divider => {
                r.line(px, py + ph / 2., px + pw, py + ph / 2., 0xff292b32, scale)
            }
            ElementKind::Button => {
                r.round_rect(px, py, pw, ph, ph / 2., 0xff1c2426, None);
                let zoom = if preview {
                    1.
                } else {
                    a.button_zoom(Action::Widget(widgets::Control::Element(index)))
                };
                r.centered_text(
                    &element.text,
                    px + pw / 2.,
                    py + (ph - 16. * scale * zoom) / 2.,
                    pw - 8. * scale,
                    11. * scale * zoom,
                    false,
                    WHITE,
                );
                if !preview && a.transition.is_none() && a.open_anim.is_none() {
                    a.hits.push(Hit {
                        x: r.ox + px,
                        y: py,
                        w: pw,
                        h: ph,
                        action: Action::Widget(widgets::Control::Element(index)),
                    });
                }
            }
        }
        if preview {
            if selected == Some(index) {
                r.round_rect(px - 1., py - 1., pw + 2., ph + 2., 3., 0, Some(MINT));
            }
            a.hits.push(Hit {
                x: r.ox + px,
                y: py,
                w: pw,
                h: ph,
                action: Action::Builder(widget_builder::Control::Select(index)),
            });
        }
    }
    r.restore(clip);
}
pub unsafe fn execute(a: &mut App, index: usize) {
    let Some(m) = a.widgets.displayed(a.page).cloned() else {
        return;
    };
    let Some(action) = m
        .layout
        .as_ref()
        .and_then(|l| l.elements.get(index))
        .and_then(|e| e.action.clone())
    else {
        return;
    };
    match action {
        ElementAction::Website { url } => {
            if widgets::https(&url).is_ok() {
                ShellExecuteW(
                    a.hwnd,
                    wide("open").as_ptr(),
                    wide(url).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                );
            }
        }
        ElementAction::Page { page } => {
            if a.page_enabled(page.id()) {
                a.navigate(page.id(), 1);
            } else {
                a.widgets.status = "Enable that feature in Settings first.".into();
            }
        }
        ElementAction::MediaToggle | ElementAction::FocusToggle | ElementAction::Drink => {
            let (page, action) = match action {
                ElementAction::MediaToggle => (0, Action::MediaPlay),
                ElementAction::FocusToggle => (1, Action::FocusToggle),
                _ => (2, Action::Drink),
            };
            if a.page_enabled(page) {
                a.action(action, 0.);
            } else {
                a.widgets.status = "Enable that feature in Settings first.".into();
            }
        }
    }
    a.draw();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_spans_pack_without_overlap_and_stay_in_the_notch() {
        let layout = Layout::starter();
        layout.validate(&widgets::Kind::Custom).unwrap();
        let (p, h) = layout.arrange();
        assert!(h <= CONTENT_HEIGHT);
        assert_eq!(p[0].width, CONTENT_WIDTH);
        assert!(p[1].x + p[1].width < p[2].x);
        assert!(p[3].y >= p[1].y + p[1].height);
    }
    #[test]
    fn rejects_oversize_unknown_binding_and_unsafe_actions() {
        let mut l = Layout::starter();
        l.columns = 0;
        assert!(l.validate(&widgets::Kind::Custom).is_err());
        l = Layout::starter();
        l.elements
            .extend(vec![Element::new(ElementKind::Metric); 12]);
        assert!(l.validate(&widgets::Kind::Custom).is_err());
        l = Layout::starter();
        l.elements[1].binding = Some(Binding::NetworkTitle);
        assert!(l.validate(&widgets::Kind::Custom).is_err());
        l = Layout::starter();
        l.elements[3].action = Some(ElementAction::Website {
            url: "file:///c:/bad.exe".into(),
        });
        assert!(l.validate(&widgets::Kind::Custom).is_err());
        assert!(serde_json::from_str::<Binding>("\"process.passwords\"").is_err());
    }
    #[test]
    fn all_legacy_kinds_have_a_valid_editable_layout() {
        for m in widgets::catalog() {
            Layout::from_manifest(&m).validate(&m.kind).unwrap();
        }
    }
}
