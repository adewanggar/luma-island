//! Inline native widget layout editor. Drafts are applied only on Save.
use crate::{widget_layout::*, *};
pub struct Session {
    pub draft: widgets::Manifest,
    pub selected: usize,
    pub field: Option<usize>,
    pub fields: [todo::TextField; 3],
    pub error: String,
    pub preview: bool,
    pub existing: bool,
    pub return_page: usize,
    pub surrogate: Option<u16>,
}
impl Session {
    fn fields(manifest: &widgets::Manifest, index: usize) -> [todo::TextField; 3] {
        let element = manifest.layout.as_ref().and_then(|l| l.elements.get(index));
        [
            todo::TextField::new(&manifest.name),
            todo::TextField::new(element.map(|e| e.text.as_str()).unwrap_or("")),
            todo::TextField::new(
                element
                    .map(|e| match &e.action {
                        Some(ElementAction::Website { url }) => url.as_str(),
                        _ => e.value.as_str(),
                    })
                    .unwrap_or(""),
            ),
        ]
    }
    fn sync(&mut self) {
        self.draft.name = self.fields[0].text();
        if let Some(element) = self
            .draft
            .layout
            .as_mut()
            .and_then(|l| l.elements.get_mut(self.selected))
        {
            if element.kind != ElementKind::Divider {
                element.text = self.fields[1].text();
            }
            if let Some(ElementAction::Website { url }) = &mut element.action {
                *url = self.fields[2].text();
            } else {
                element.value = self.fields[2].text();
            }
        }
    }
    fn select(&mut self, index: usize) {
        self.sync();
        let count = self
            .draft
            .layout
            .as_ref()
            .map(|l| l.elements.len())
            .unwrap_or(0);
        self.selected = index.min(count.saturating_sub(1));
        self.refresh_fields();
    }
    fn refresh_fields(&mut self) {
        self.fields = Self::fields(&self.draft, self.selected);
        self.field = None;
    }
    fn validate(&self) -> Result<(), String> {
        self.draft.validate()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Select(usize),
    Field(usize),
    Add(ElementKind),
    Move(i32),
    Remove,
    Columns,
    Span,
    Align,
    Title,
    Binding,
    Action,
    Preview,
    Save,
    Cancel,
}
pub unsafe fn open(a: &mut App, edit: bool) {
    if a.widgets.editing() {
        return;
    }
    let return_page = a.page;
    let selected = if edit {
        a.widgets.displayed(a.page).cloned()
    } else {
        None
    };
    let existing = selected.is_some();
    let mut draft = selected.unwrap_or_else(|| widgets::Manifest {
        schema: 2,
        id: format!("community.widget-{}", Local::now().timestamp_millis()),
        name: "My widget".into(),
        version: "1.0.0".into(),
        author: "You".into(),
        description: "A custom page made in Luma's layout editor.".into(),
        kind: widgets::Kind::Custom,
        target: String::new(),
        links: vec![],
        layout: Some(Layout::starter()),
    });
    draft.layout = Some(Layout::from_manifest(&draft));
    draft.schema = 2;
    let fields = Session::fields(&draft, 0);
    a.navigate(10, 1);
    a.page = 10;
    a.expanded = true;
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    a.widgets.builder = Some(Session {
        draft,
        selected: 0,
        field: None,
        fields,
        error: String::new(),
        preview: false,
        existing,
        return_page,
        surrogate: None,
    });
    a.widgets.cancel_network();
    a.closing = None;
    SetForegroundWindow(a.hwnd);
    SetFocus(a.hwnd);
    a.draw();
}
fn action_name(action: &Option<ElementAction>) -> &'static str {
    match action {
        Some(ElementAction::Website { .. }) => "Open website",
        Some(ElementAction::Page { page: Page::Tasks }) => "Open Tasks",
        Some(ElementAction::Page { page: Page::Focus }) => "Open Focus",
        Some(ElementAction::Page { .. }) => "Open Music",
        Some(ElementAction::MediaToggle) => "Play / pause",
        Some(ElementAction::FocusToggle) => "Start / pause Focus",
        Some(ElementAction::Drink) => "Log water",
        None => "Choose action",
    }
}
fn next_version(value: &str) -> String {
    let mut n: Vec<u32> = value.split('.').map(|s| s.parse().unwrap_or(0)).collect();
    if n.len() != 3 {
        return "1.0.1".into();
    }
    for index in (0..3).rev() {
        if let Some(next) = n[index].checked_add(1) {
            n[index] = next;
            break;
        }
        n[index] = 0;
    }
    format!("{}.{}.{}", n[0], n[1], n[2])
}
pub unsafe fn act(a: &mut App, control: Control) {
    let Some(s) = a.widgets.builder.as_mut() else {
        return;
    };
    s.sync();
    match control {
        Control::Cancel => {
            close(a, None);
            return;
        }
        Control::Save => {
            if let Err(e) = s.validate() {
                s.error = e;
                a.draw();
                return;
            }
            let mut draft = s.draft.clone();
            let configure = s.existing;
            if configure {
                draft.version = next_version(&draft.version);
            }
            let mut library = a.widgets.library.clone();
            library.selected = Some(draft.id.clone());
            if let Err(e) = library
                .install(draft.clone(), configure)
                .and_then(|_| library.save(&a.store.root))
            {
                a.widgets.builder.as_mut().unwrap().error = e;
                a.draw();
                return;
            }
            a.widgets.library = library;
            a.widgets.cancel_network();
            a.widgets.status.clear();
            close(a, Some(widgets::page_id(&draft.id)));
            return;
        }
        Control::Field(index) => {
            if index < 3 {
                s.field = Some(index);
                s.fields[index].anchor = 0;
                s.fields[index].cursor = s.fields[index].chars.len();
                SetForegroundWindow(a.hwnd);
                SetFocus(a.hwnd);
            }
        }
        Control::Select(index) => s.select(index),
        Control::Preview => {
            s.preview = !s.preview;
            s.field = None;
        }
        Control::Add(kind) => {
            let layout = s.draft.layout.as_mut().unwrap();
            if layout.elements.len() >= 12 {
                s.error = "Up to 12 elements per page.".into();
                a.draw();
                return;
            }
            layout.elements.push(Element::new(kind));
            let next = layout.elements.len() - 1;
            s.select(next);
        }
        Control::Columns => {
            let layout = s.draft.layout.as_mut().unwrap();
            layout.columns = layout.columns % 3 + 1;
            for e in &mut layout.elements {
                e.span = e.span.min(layout.columns);
            }
            s.field = None;
        }
        Control::Move(delta) => {
            let layout = s.draft.layout.as_mut().unwrap();
            let next = s.selected as i32 + delta;
            if next >= 0 && (next as usize) < layout.elements.len() {
                layout.elements.swap(s.selected, next as usize);
                s.selected = next as usize;
            }
            s.refresh_fields();
        }
        Control::Remove => {
            let layout = s.draft.layout.as_mut().unwrap();
            if s.selected < layout.elements.len() {
                layout.elements.remove(s.selected);
            }
            s.selected = s.selected.min(layout.elements.len().saturating_sub(1));
            s.refresh_fields();
        }
        Control::Span | Control::Align | Control::Title | Control::Binding | Control::Action => {
            let layout = s.draft.layout.as_mut().unwrap();
            if let Some(e) = layout.elements.get_mut(s.selected) {
                match control {
                    Control::Span => e.span = e.span % layout.columns + 1,
                    Control::Align => {
                        e.align = match e.align {
                            Align::Left => Align::Center,
                            Align::Center => Align::Right,
                            Align::Right => Align::Left,
                        }
                    }
                    Control::Title => {
                        if e.kind == ElementKind::Text {
                            e.title = !e.title;
                        }
                    }
                    Control::Binding => {
                        if matches!(e.kind, ElementKind::Text | ElementKind::Metric) {
                            let choices: Vec<_> = Binding::ALL
                                .into_iter()
                                .filter(|b| {
                                    !matches!(b, Binding::NetworkTitle | Binding::NetworkDetail)
                                        || matches!(
                                            s.draft.kind,
                                            widgets::Kind::Github | widgets::Kind::Website
                                        )
                                })
                                .collect();
                            e.binding = match e.binding {
                                None => choices.first().copied(),
                                Some(b) => choices
                                    .iter()
                                    .position(|v| *v == b)
                                    .and_then(|i| choices.get(i + 1).copied()),
                            };
                        }
                    }
                    Control::Action => {
                        if e.kind == ElementKind::Button {
                            e.action = Some(match &e.action {
                                Some(ElementAction::Page { page: Page::Music }) => {
                                    ElementAction::Page { page: Page::Tasks }
                                }
                                Some(ElementAction::Page { page: Page::Tasks }) => {
                                    ElementAction::Page { page: Page::Focus }
                                }
                                Some(ElementAction::Page { page: Page::Focus }) => {
                                    ElementAction::Website {
                                        url: "https://github.com".into(),
                                    }
                                }
                                Some(ElementAction::Website { .. }) => ElementAction::MediaToggle,
                                Some(ElementAction::MediaToggle) => ElementAction::FocusToggle,
                                Some(ElementAction::FocusToggle) => ElementAction::Drink,
                                _ => ElementAction::Page { page: Page::Music },
                            });
                        }
                    }
                    _ => {}
                }
            }
            s.refresh_fields();
        }
    }
    let s = a.widgets.builder.as_mut().unwrap();
    s.error = s.validate().err().unwrap_or_default();
    a.draw();
}
unsafe fn close(a: &mut App, page: Option<usize>) {
    let Some(s) = a.widgets.builder.take() else {
        return;
    };
    a.widgets.view = widgets::View::Installed;
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    let target = page.unwrap_or(s.return_page);
    if a.page_enabled(target) {
        a.navigate(target, 1);
    } else {
        a.page = 10;
        a.expanded = true;
        a.draw();
    }
    a.draw();
    a.closing = if a.hover { None } else { Some(Instant::now()) };
    if a.closing.is_some() {
        a.animate();
    }
}
pub unsafe fn key(a: &mut App, key: u16) -> bool {
    if a.widgets.builder.is_none() {
        return false;
    }
    if key == VK_ESCAPE {
        act(a, Control::Cancel);
        return true;
    }
    if key == VK_RETURN {
        act(a, Control::Save);
        return true;
    }
    let s = a.widgets.builder.as_mut().unwrap();
    if key == VK_TAB {
        let element = s
            .draft
            .layout
            .as_ref()
            .and_then(|l| l.elements.get(s.selected));
        let mut fields = vec![0];
        if let Some(e) = element {
            if e.kind != ElementKind::Divider {
                fields.push(1);
            }
            if matches!(e.action, Some(ElementAction::Website { .. }))
                || (e.kind == ElementKind::Metric && e.binding.is_none())
            {
                fields.push(2);
            }
        }
        let next = s
            .field
            .and_then(|f| fields.iter().position(|i| *i == f))
            .map(|i| fields[(i + 1) % fields.len()])
            .unwrap_or(0);
        act(a, Control::Field(next));
        return true;
    }
    let Some(index) = s.field else {
        return true;
    };
    let f = &mut s.fields[index];
    let shift = GetKeyState(VK_SHIFT as i32) < 0;
    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
    match key {
        VK_LEFT => f.move_to(f.cursor.saturating_sub(1), shift),
        VK_RIGHT => f.move_to(f.cursor + 1, shift),
        VK_HOME => f.move_to(0, shift),
        VK_END => f.move_to(f.chars.len(), shift),
        VK_BACK => f.erase(true),
        VK_DELETE => f.erase(false),
        0x41 if ctrl => {
            f.anchor = 0;
            f.cursor = f.chars.len();
        }
        0x56 if ctrl => {
            if let Some(value) = todo::read_clipboard(a.hwnd) {
                f.insert(
                    &value,
                    if index == 0 {
                        40
                    } else if index == 2 {
                        1024
                    } else {
                        120
                    },
                );
            }
        }
        _ => return true,
    }
    s.sync();
    s.error.clear();
    a.draw();
    true
}
pub unsafe fn character(a: &mut App, code: u16) {
    let Some(s) = a.widgets.builder.as_mut() else {
        return;
    };
    let Some(index) = s.field else {
        return;
    };
    let ch = if (0xd800..=0xdbff).contains(&code) {
        s.surrogate = Some(code);
        return;
    } else if (0xdc00..=0xdfff).contains(&code) {
        s.surrogate.take().and_then(|high| {
            char::from_u32(0x10000 + (((high - 0xd800) as u32) << 10) + (code - 0xdc00) as u32)
        })
    } else {
        s.surrogate = None;
        char::from_u32(code as u32)
    };
    if let Some(ch) = ch.filter(|c| !c.is_control()) {
        s.fields[index].insert(
            &ch.to_string(),
            if index == 0 {
                40
            } else if index == 2 {
                1024
            } else {
                120
            },
        );
        s.sync();
        s.error.clear();
        a.draw();
    }
}
pub unsafe fn scroll(a: &mut App, delta: i32) {
    if let Some(s) = &a.widgets.builder {
        let index = if delta < 0 {
            s.selected + 1
        } else {
            s.selected.saturating_sub(1)
        };
        act(a, Control::Select(index));
    }
}
unsafe fn button(
    a: &mut App,
    r: &mut Renderer,
    text: &str,
    x: f32,
    y: f32,
    w: f32,
    control: Control,
) {
    ui::button(a, r, text, x, y, w, 23., 0, Action::Builder(control));
}
unsafe fn field(a: &mut App, r: &mut Renderer, index: usize, label: &str, x: f32, y: f32, w: f32) {
    let s = a.widgets.builder.as_ref().unwrap();
    let f = &s.fields[index];
    let focused = s.field == Some(index);
    r.text(label, x, y - 13., w, 8.5, false, DIM);
    r.round_rect(
        x,
        y,
        w,
        25.,
        7.,
        0xff1e2227,
        Some(if focused { MINT } else { 0xff34383d }),
    );
    let content = f.text();
    let cursor: String = f.chars[..f.cursor].iter().collect();
    let caret = r.text_width(&cursor, 10., false);
    let offset = (caret - (w - 18.)).max(0.);
    let clip = r.save();
    r.clip(r.ox + x + 5., y + 2., w - 10., 21.);
    let selection = f.range();
    if focused && !selection.is_empty() {
        let prefix: String = f.chars[..selection.start].iter().collect();
        let selected: String = f.chars[selection].iter().collect();
        let sx = r.text_width(&prefix, 10., false);
        let sw = r.text_width(&selected, 10., false);
        r.rect(x + 6. + sx - offset, y + 4., sw, 17., 0xff35534c);
    }
    r.text(&content, x + 6. - offset, y + 6., 1200., 10., false, WHITE);
    if focused {
        r.rect(x + 6. + caret - offset, y + 4., 1., 17., MINT);
    }
    r.restore(clip);
    a.hits.push(Hit {
        x: r.ox + x,
        y,
        w,
        h: 25.,
        action: Action::Builder(Control::Field(index)),
    });
}
pub unsafe fn draw(a: &mut App, r: &mut Renderer) {
    let s = a.widgets.builder.as_ref().unwrap();
    let draft = s.draft.clone();
    let selected = s.selected;
    let preview = s.preview;
    let error = s.error.clone();
    let layout = draft.layout.clone().unwrap();
    if preview {
        r.text(&draft.name, 36., 39., 330., 17., true, WHITE);
        let hits = a.hits.len();
        widget_layout::render(a, r, &draft, &layout, 36., 76., 1., None, true);
        a.hits.truncate(hits);
        button(a, r, "Back to editor", 36., 238., 132., Control::Preview);
        button(a, r, "Save widget", 382., 238., 132., Control::Save);
        return;
    }
    r.text("Widget layout", 36., 39., 240., 16., true, WHITE);
    button(
        a,
        r,
        &format!("{} columns", layout.columns),
        36.,
        68.,
        104.,
        Control::Columns,
    );
    button(a, r, "Full preview", 155., 68., 120., Control::Preview);
    r.round_rect(34., 100., 250., 96., 12., 0xff080b0d, Some(0xff282f35));
    widget_layout::render(a, r, &draft, &layout, 37., 106., 0.5, Some(selected), true);
    r.text(
        "Click an element · scroll to select",
        36.,
        199.,
        250.,
        8.,
        false,
        DIM,
    );
    for (kind, label, x, w) in [
        (ElementKind::Text, "+ Text", 32., 58.),
        (ElementKind::Metric, "+ Metric", 90., 67.),
        (ElementKind::Button, "+ Button", 157., 70.),
        (ElementKind::Divider, "+ Line", 227., 57.),
    ] {
        button(a, r, label, x, 214., w, Control::Add(kind));
    }
    r.line(295., 42., 295., 232., 0xff25292e, 1.);
    field(a, r, 0, "Page name", 310., 52., 208.);
    if let Some(element) = layout.elements.get(selected) {
        r.text(
            &format!(
                "Element {} / {} · {:?}",
                selected + 1,
                layout.elements.len(),
                element.kind
            ),
            310.,
            83.,
            208.,
            9.,
            true,
            MINT,
        );
        if element.kind != ElementKind::Divider {
            field(a, r, 1, "Text / label", 310., 112., 208.);
        }
        if matches!(element.action, Some(ElementAction::Website { .. })) {
            field(a, r, 2, "HTTPS URL", 310., 158., 208.);
        } else if matches!(element.kind, ElementKind::Text | ElementKind::Metric) {
            if element.binding.is_none() && element.kind == ElementKind::Metric {
                field(a, r, 2, "Static value (metrics)", 310., 158., 208.);
            } else if let Some(binding) = element.binding {
                r.text(binding.label(), 310., 151., 208., 11., true, WHITE);
            }
        }
        if element.kind == ElementKind::Button {
            button(
                a,
                r,
                action_name(&element.action),
                306.,
                185.,
                212.,
                Control::Action,
            );
        } else if matches!(element.kind, ElementKind::Text | ElementKind::Metric) {
            button(
                a,
                r,
                &format!(
                    "Data: {}",
                    element.binding.map(|b| b.label()).unwrap_or("static")
                ),
                306.,
                185.,
                212.,
                Control::Binding,
            );
        }
        button(
            a,
            r,
            &format!("Span {}", element.span),
            306.,
            211.,
            64.,
            Control::Span,
        );
        button(a, r, "↑", 372., 211., 27., Control::Move(-1));
        button(a, r, "↓", 402., 211., 27., Control::Move(1));
        button(a, r, "Remove", 432., 211., 87., Control::Remove);
        if element.kind == ElementKind::Text {
            button(
                a,
                r,
                if element.title { "Title" } else { "Body" },
                226.,
                39.,
                60.,
                Control::Title,
            );
        }
        if matches!(element.kind, ElementKind::Text | ElementKind::Metric) {
            button(
                a,
                r,
                &format!("{:?}", element.align),
                155.,
                39.,
                63.,
                Control::Align,
            );
        }
    } else {
        r.text(
            "Add an element to begin.",
            310.,
            106.,
            208.,
            11.,
            false,
            DIM,
        );
    }
    button(a, r, "Cancel", 33., 242., 72., Control::Cancel);
    button(a, r, "Save widget", 400., 242., 120., Control::Save);
    r.text(&error, 112., 249., 278., 8., false, RED);
}
pub unsafe fn ui_check(a: &mut App, results: &mut Vec<String>) -> Result<(), String> {
    let old_library = a.widgets.library.clone();
    let state = a.state.clone();
    let page = a.page;
    let expanded = a.expanded;
    let hover = a.hover;
    a.page = 10;
    a.expanded = true;
    a.hover = true;
    a.open_anim = None;
    a.transition = None;
    open(a, false);
    assert!(
        a.widgets.builder.is_some()
            && a.widgets.library.installed.len() == old_library.installed.len()
    );
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widget-builder.png"))?;
    act(a, Control::Field(0));
    a.widgets.builder.as_mut().unwrap().fields[0] = todo::TextField::new("Ruang Harian 🎧");
    act(a, Control::Select(1));
    act(a, Control::Move(1));
    act(a, Control::Align);
    let selected = a.widgets.builder.as_ref().unwrap().selected;
    assert_eq!(selected, 2);
    act(a, Control::Preview);
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widget-builder-preview.png"))?;
    act(a, Control::Preview);
    a.hover = false;
    a.closing = Some(Instant::now() - Duration::from_secs(1));
    a.animation_tick();
    assert!(a.expanded && a.closing.is_none());
    act(a, Control::Remove);
    assert_eq!(
        a.widgets
            .builder
            .as_ref()
            .unwrap()
            .draft
            .layout
            .as_ref()
            .unwrap()
            .elements[2]
            .text,
        "Open tasks"
    );
    act(a, Control::Select(2));
    act(a, Control::Action);
    act(a, Control::Action);
    assert!(
        matches!(&a.widgets.builder.as_ref().unwrap().draft.layout.as_ref().unwrap().elements[2].action,Some(ElementAction::Website{url}) if url=="https://github.com")
    );
    act(a, Control::Cancel);
    assert_eq!(
        a.widgets.library.installed.len(),
        old_library.installed.len()
    );
    results.push("PASS inline layout builder previews native elements, reorders/aligns them, keeps editing open and discards drafts on Cancel".into());
    a.page = 10;
    a.hover = true;
    a.expanded = true;
    a.open_anim = None;
    a.transition = None;
    open(a, false);
    let id = a.widgets.builder.as_ref().unwrap().draft.id.clone();
    act(a, Control::Add(ElementKind::Divider));
    act(a, Control::Save);
    let custom = widgets::page_id(&id);
    assert!(a.widgets.builder.is_none() && a.page == custom && a.active_pages().contains(&custom));
    a.open_anim = None;
    a.transition = None;
    a.draw();
    a.renderer
        .as_ref()
        .unwrap()
        .save_png(&a.store.root.join("screenshots/widget-custom-page.png"))?;
    assert!(a
        .hits
        .iter()
        .any(|h| matches!(h.action,Action::Dot(p) if p==custom)));
    let stored = widgets::Library::load(&a.store.root).0;
    assert!(stored.page(custom).unwrap().manifest.layout.is_some());
    let index = a.active_pages().iter().position(|p| *p == custom).unwrap();
    a.step_page(-1);
    assert_ne!(a.page, custom);
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    a.navigate(custom, 1);
    a.transition = None;
    a.open_anim = None;
    assert_eq!(a.active_pages()[index], custom);
    open(a, true);
    act(a, Control::Span);
    act(a, Control::Save);
    assert_eq!(
        a.widgets.library.page(custom).unwrap().manifest.version,
        "1.0.1"
    );
    assert_eq!(widgets::page_id(&id), custom);
    results.push("PASS saving a custom layout creates a real swipe/dot page; edits persist on the same page identity with a shareable version increment".into());
    a.open_anim = None;
    a.transition = None;
    a.queued = None;
    let m = a.widgets.library.page(custom).unwrap().manifest.clone();
    for index in 0..20 {
        let mut extra = m.clone();
        extra.id = format!("fixture.extra-{index}");
        a.widgets.library.install(extra, false)?;
    }
    let index = a
        .widgets
        .library
        .installed
        .iter()
        .position(|w| widgets::page_id(&w.manifest.id) == custom)
        .unwrap();
    let last = a.widgets.library.installed.len() - 1;
    widgets::act(a, widgets::Control::Move(index, (last - index) as i32));
    assert_eq!(a.page, custom);
    assert_eq!(a.active_pages().last(), Some(&custom));
    a.draw();
    assert!(
        a.hits
            .iter()
            .filter(|h| matches!(h.action, Action::Dot(_)))
            .count()
            <= 13
    );
    assert!(a.hits.iter().any(|h| h.action == Action::Dot(custom)));
    results.push("PASS large widget carousels keep a bounded row of page dots and preserve the selected page when reordered".into());
    let pending = widget_layout::value(a, &m, Binding::Tasks);
    assert!(!pending.is_empty());
    a.state.pages[4] = false;
    assert_eq!(widget_layout::value(a, &m, Binding::Tasks), "Disabled");
    let before = a.page;
    widget_layout::execute(a, 3);
    assert_eq!(a.page, before);
    a.state.pages[10] = false;
    assert!(!a.page_enabled(custom) && !a.active_pages().contains(&custom));
    results.push("PASS custom data bindings and button actions respect feature switches; disabling Widgets removes their pages from the carousel".into());
    a.state = state;
    a.widgets.library = old_library;
    a.widgets.library.save(&a.store.root)?;
    a.widgets.builder = None;
    a.widgets.view = widgets::View::Installed;
    a.page = page;
    a.expanded = expanded;
    a.hover = hover;
    a.closing = None;
    a.transition = None;
    a.queued = None;
    a.open_anim = None;
    a.draw();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn draft_edits_are_isolated_and_unicode_roundtrips() {
        let m = widgets::Manifest {
            schema: 2,
            id: "test.builder".into(),
            name: "Original".into(),
            version: "1.0.0".into(),
            author: "You".into(),
            description: "Example".into(),
            kind: widgets::Kind::Custom,
            target: String::new(),
            links: vec![],
            layout: Some(Layout::starter()),
        };
        let mut s = Session {
            fields: Session::fields(&m, 0),
            draft: m.clone(),
            selected: 0,
            field: None,
            error: String::new(),
            preview: false,
            existing: false,
            return_page: 10,
            surrogate: None,
        };
        s.fields[0] = todo::TextField::new("Halaman 🎧");
        s.sync();
        assert_eq!(m.name, "Original");
        assert_eq!(s.draft.name, "Halaman 🎧");
        s.validate().unwrap();
    }
}
