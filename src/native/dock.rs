use crate::{graphics::Renderer, *};

// Keep cells fixed while the glyphs grow, including for custom widget pages.
fn cells(pages: &[usize], page: usize) -> (&[usize], f32) {
    let index = pages.iter().position(|&id| id == page).unwrap_or(0);
    let start = index.saturating_sub(6).min(pages.len().saturating_sub(13));
    let visible = &pages[start..(start + 13).min(pages.len())];
    (visible, (276. / visible.len().max(1) as f32).min(24.))
}
fn hover(a: &App, id: usize) -> f32 {
    ((a.button_zoom(Action::Dot(id)) - 1.) * 20.).clamp(0., 1.)
}
pub fn gaze(a: &App, pages: &[usize]) -> f32 {
    let (visible, step) = cells(pages, a.page);
    let mid = visible.len().saturating_sub(1) as f32 * 0.5;
    visible
        .iter()
        .enumerate()
        .map(|(i, &id)| hover(a, id) * (i as f32 - mid) * step / 18.)
        .sum::<f32>()
        .clamp(-7., 7.)
}
pub unsafe fn draw(a: &mut App, r: &Renderer, pages: &[usize], w: f32, h: f32, t: f32, slide: f32) {
    let (items, step) = cells(pages, a.page);
    if items.len() < 2 {
        return;
    }
    let mid = (items.len() - 1) as f32 * 0.5;
    let index = |id| items.iter().position(|&i| i == id).map(|i| i as f32 - mid);
    let active = index(a.page).unwrap_or(0.);
    let old = a
        .transition
        .as_ref()
        .and_then(|tr| index(tr.from))
        .unwrap_or(active);
    let selected = old + (active - old) * slide;
    let tint = |color: u32, k: f32| (color & 0xffffff) | (((k * 255.) as u32) << 24);
    if t < 1. {
        let length = 15. + mid * 17.;
        r.round_rect(
            (w - length) * 0.5,
            h - 8.5,
            length,
            2.5,
            1.25,
            tint(0x36363e, 1. - t),
            None,
        );
        r.round_rect(
            w * 0.5 + selected * 8.5 - 7.5,
            h - 9.,
            15.,
            3.5,
            1.75,
            tint(MINT, 1. - t),
            None,
        );
    }
    let y = h - 5. + t * 8.;
    for (i, &id) in items.iter().enumerate() {
        let offset = i as f32 - mid;
        let x = w * 0.5 + offset * step;
        a.hits.push(Hit {
            x: r.ox + x - step * 0.5,
            y: h - 14.,
            w: step,
            h: 14. + 21. * t,
            action: Action::Dot(id),
        });
        if t <= 0. {
            continue;
        }
        let hot = hover(a, id);
        let near = items.get(i.wrapping_sub(1)).map_or(0., |&p| hover(a, p))
            + items.get(i + 1).map_or(0., |&p| hover(a, p));
        let raise = hot * 3. + near * 0.75;
        let cx = x;
        let cy = y - raise;
        if hot > 0. {
            r.ellipse(cx - 11., cy - 11., 22., 22., tint(0xffffff, 0.13 * hot * t));
        }
        let ink = if id == a.page {
            MINT
        } else if hot > 0.1 {
            WHITE
        } else {
            0xffa5a8b4
        };
        icon(
            r,
            id,
            cx,
            cy,
            (0.78 + 0.22 * t) * (1. + 0.23 * hot + 0.07 * near),
            tint(ink, t),
        );
    }
    r.round_rect(
        w * 0.5 + selected * step - 3.,
        y + 10.,
        6.,
        2.,
        1.,
        tint(MINT, t),
        None,
    );
}

unsafe fn icon(r: &Renderer, id: usize, x: f32, y: f32, s: f32, c: u32) {
    let line = |u: f32, v: f32, a: f32, b: f32| {
        r.line(x + u * s, y + v * s, x + a * s, y + b * s, c, 1.45 * s)
    };
    let dot = |u: f32, v: f32, d: f32| {
        r.ellipse(x + (u - d) * s, y + (v - d) * s, 2. * d * s, 2. * d * s, c)
    };
    let frame = |u: f32, v: f32, w: f32, h: f32| {
        r.round_rect(x + u * s, y + v * s, w * s, h * s, 1.6 * s, 0, Some(c))
    };
    let path = |p: &[(f32, f32)]| {
        for pair in p.windows(2) {
            line(pair[0].0, pair[0].1, pair[1].0, pair[1].1)
        }
    };
    match id {
        0 => {
            path(&[(-3., 4.), (-3., -4.), (5., -5.5), (5., 2.5)]);
            dot(-4.5, 4., 2.);
            dot(3.5, 2.5, 2.);
        }
        1 => {
            r.circle_outline(x, y + s, 5. * s, c, 1.4 * s);
            line(-2., -6., 2., -6.);
            line(0., 1., 2., -1.5);
        }
        2 => {
            path(&[
                (0., -6.),
                (-3.8, -0.5),
                (-4.3, 1.7),
                (-3.6, 4.),
                (-2., 5.5),
                (0., 6.),
                (2., 5.5),
                (3.6, 4.),
                (4.3, 1.7),
                (3.8, -0.5),
                (0., -6.),
            ]);
        }
        3 => {
            frame(-6., -3., 12., 8.);
            path(&[(-6., -2.), (-6., -5.), (-2., -5.), (0., -3.)]);
        }
        4 => {
            r.circle_outline(x, y, 5.8 * s, c, 1.35 * s);
            path(&[(-3., 0.), (-0.8, 2.2), (3., -2.)]);
        }
        5 => {
            frame(-4.5, -4.5, 9., 10.5);
            line(-2., -5., 2., -5.);
            line(-2.5, -1., 2.5, -1.);
            line(-2.5, 2., 1., 2.);
        }
        6 => {
            frame(-6., -4., 12., 9.);
            dot(0., 0.5, 2.4);
            line(-2., -5.5, 2., -5.5);
        }
        7 => path(&[
            (-7., 1.),
            (-4., 1.),
            (-2., -5.),
            (1.5, 5.),
            (4., -1.),
            (7., -1.),
        ]),
        8 => {
            r.circle_outline(x, y, 3. * s, c, 1.3 * s);
            for i in 0..8 {
                let (u, v) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(4.6 * u, 4.6 * v, 6.5 * u, 6.5 * v);
            }
        }
        9 => {
            for (u, v) in [(-4.5, -2.), (0., 2.), (4.5, -1.)] {
                line(u, -5.5, u, 5.5);
                dot(u, v, 1.9);
            }
        }
        10 => {
            for u in [-5.5, 1.] {
                for v in [-5.5, 1.] {
                    frame(u, v, 4.5, 4.5);
                }
            }
        }
        _ => {
            frame(-5.5, -5.5, 11., 11.);
            line(-3., 0., 3., 0.);
            line(0., -3., 0., 3.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dock_keeps_active_widget_inside_controls() {
        let ids: Vec<_> = (0..30).collect();
        for page in 0..30 {
            let (visible, step) = cells(&ids, page);
            assert!(visible.contains(&page) && visible.len() == 13);
            assert!(visible.len() as f32 * step <= 276.01 && step >= 21.);
        }
        assert_eq!(cells(&[0, 3, 7], 7), (&[0, 3, 7][..], 24.));
    }
}
