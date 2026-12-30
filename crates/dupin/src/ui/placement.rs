use dupin_core::{DisplaySelection, Position};
use objc2_foundation::NSRect;
use rune::{Align, DisplayTarget, OverlayPlacement, ResizeAnchor, ScreenEdge, Tx};

use super::Ui;

const SPOTLIGHT_EDGE_MARGIN: f32 = 180.0;

impl Ui {
    pub(super) fn place_panel(&mut self, tx: &mut Tx) {
        self.position = self.configured_position;
        self.display_notice = None;
        let edge = panel_edge(self.position);
        tx.set_resize_anchor(resize_anchor(self.position));
        let geometry = (!rune::tooling::is_headless())
            .then(|| dupin_mac::window::display_geometry(self.display))
            .flatten();
        let screen = match &geometry {
            Some(geometry) => Some(PanelScreen::new(geometry)),
            None if rune::tooling::is_headless() => PanelScreen::simulated(),
            None => None,
        };
        if screen != self.screen {
            self.screen = screen;
            self.prefs
                .update(move |prefs, _| prefs.reflect_panel_screen(screen));
        }
        self.fit_list();
        let (display, align, inset, margin) = if let Some(screen) = geometry {
            self.display_notice = screen.notice;
            let place = panel_offsets(
                screen.frame,
                screen.visible_frame,
                self.theme.panel_width,
                self.position,
            );
            (
                DisplayTarget::Native(rune::NativeDisplayId::MacOS(screen.native_id)),
                Align::Start,
                place.inset,
                place.margin,
            )
        } else {
            let display = match self.display {
                DisplaySelection::Mouse => DisplayTarget::UnderPointer,
                DisplaySelection::Main | DisplaySelection::Active => DisplayTarget::Primary,
            };
            (display, Align::Center, 0.0, SPOTLIGHT_EDGE_MARGIN)
        };
        self.me.place(
            display,
            OverlayPlacement::Edge {
                edge,
                margin,
                align,
                inset,
            },
        );
    }

    pub(crate) fn displays_changed(&mut self, tx: &mut Tx) {
        if self.shown {
            self.place_panel(tx);
        }
    }

    pub(super) fn fit_list(&mut self) {
        self.list_fit = match self.screen {
            Some(screen) => screen.list_fit(
                self.theme.panel_width,
                self.rows,
                f32::from(self.theme.row_height),
                self.position,
            ),
            None => crate::view::list_fit(None, self.rows, f32::from(self.theme.row_height), self.position),
        };
    }

    pub(crate) fn panel_room(&self) -> Option<f32> {
        self.screen
            .and_then(|screen| screen.panel_room(self.theme.panel_width, self.position))
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelScreen {
    frame: NSRect,
    visible: NSRect,
}

impl PanelScreen {
    fn new(geometry: &dupin_mac::window::DisplayGeometry) -> Self {
        Self {
            frame: geometry.frame,
            visible: geometry.visible_frame,
        }
    }

    pub fn current(selection: DisplaySelection) -> Option<Self> {
        if rune::tooling::is_headless() {
            return Self::simulated();
        }
        dupin_mac::window::display_geometry(selection).map(|geometry| Self::new(&geometry))
    }

    fn simulated() -> Option<Self> {
        let value = std::env::var("DUPIN_HEADLESS_DISPLAY").ok()?;
        let screen = Self::parse(&value);
        if screen.is_none() {
            crate::log::warn(&format!(
                "DUPIN_HEADLESS_DISPLAY is {value:?}, not <width>x<height>; using the default list"
            ));
        }
        screen
    }

    pub(crate) fn parse(value: &str) -> Option<Self> {
        let (w, h) = value.split_once('x')?;
        let (w, h) = (w.trim().parse::<f64>().ok()?, h.trim().parse::<f64>().ok()?);
        if !(w > 0.0 && h > 0.0) {
            return None;
        }
        let area = NSRect::new(
            objc2_foundation::NSPoint::new(0.0, 0.0),
            objc2_foundation::NSSize::new(w, h),
        );
        Some(Self {
            frame: area,
            visible: area,
        })
    }

    pub fn list_room(self, width: u16, position: Position) -> f32 {
        panel_offsets(self.frame, self.visible, width, position).list_room
    }

    fn list_fit(
        self,
        width: u16,
        rows: dupin_core::Rows,
        row_height: f32,
        position: Position,
    ) -> crate::view::ListFit {
        crate::view::list_fit(Some(self.list_room(width, position)), rows, row_height, position)
    }

    pub fn panel_room(self, width: u16, position: Position) -> Option<f32> {
        position
            .holds_field_edge()
            .then(|| (self.list_room(width, position) + crate::app::HEADER_HEIGHT).floor())
    }
}

#[derive(Debug, PartialEq)]
struct PanelOffsets {
    inset: f32,
    margin: f32,
    list_room: f32,
}

fn panel_edge(position: Position) -> ScreenEdge {
    if position.grows_up() {
        ScreenEdge::Bottom
    } else {
        ScreenEdge::Top
    }
}

fn resize_anchor(position: Position) -> ResizeAnchor {
    if position.grows_up() {
        ResizeAnchor::Bottom
    } else {
        ResizeAnchor::TopLeft
    }
}

fn panel_offsets(frame: NSRect, visible: NSRect, width: u16, position: Position) -> PanelOffsets {
    let inset = visible.origin.x - frame.origin.x + ((visible.size.width - f64::from(width)) / 2.0).max(0.0);
    let outside = if position.grows_up() {
        visible.origin.y - frame.origin.y
    } else {
        frame.max().y - visible.max().y
    };
    let room = (visible.size.height - f64::from(crate::app::HEADER_HEIGHT)).max(0.0);
    let offset = match position {
        Position::Center => room / 2.0,
        Position::Top | Position::Bottom => f64::from(SPOTLIGHT_EDGE_MARGIN).min(room),
    };
    PanelOffsets {
        inset: inset as f32,
        margin: (outside + offset) as f32,
        list_room: (room - offset) as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use objc2_foundation::{NSPoint, NSSize};

    fn rect(x: f64, y: f64, width: f64, height: f64) -> NSRect {
        NSRect::new(NSPoint::new(x, y), NSSize::new(width, height))
    }

    fn offsets(inset: f32, margin: f32, list_room: f32) -> PanelOffsets {
        PanelOffsets {
            inset,
            margin,
            list_room,
        }
    }

    #[test]
    fn places_the_query_inside_the_selected_screens_visible_frame() {
        let frame = rect(100.0, -900.0, 1440.0, 900.0);
        let visible = rect(160.0, -850.0, 1380.0, 820.0);
        assert_eq!(
            panel_offsets(frame, visible, 680, Position::Center),
            offsets(410.0, 408.0, 378.0)
        );
        assert_eq!(
            panel_offsets(frame, visible, 680, Position::Top),
            offsets(410.0, 210.0, 576.0)
        );
        assert_eq!(
            panel_offsets(frame, visible, 400, Position::Center),
            offsets(550.0, 408.0, 378.0)
        );
    }

    #[test]
    fn top_spacing_cannot_push_the_query_below_the_visible_area() {
        let frame = rect(-800.0, 200.0, 800.0, 150.0);
        let visible = rect(-800.0, 200.0, 800.0, 120.0);
        assert_eq!(
            panel_offsets(frame, visible, 680, Position::Top),
            offsets(60.0, 86.0, 0.0)
        );
    }

    #[test]
    fn a_simulated_display_sizes_the_list_as_a_real_one_would() {
        use dupin_core::Rows;
        let budget = |room| crate::view::list_fit(room, Rows::Auto, 52.0, Position::Center).budget;
        let real = rect(0.0, 0.0, 1728.0, 2560.0);
        let room = panel_offsets(real, real, 680, Position::Center).list_room;
        let simulated = PanelScreen::parse("1728x2560").unwrap();
        assert_eq!(simulated.list_room(680, Position::Center), room);
        assert_eq!(
            budget(Some(room)),
            832.0,
            "a 2560-point display reaches the list's maximum"
        );
        let short = PanelScreen::parse("1440x900").unwrap();
        assert_eq!(budget(Some(short.list_room(680, Position::Center))), budget(None));
        for bad in ["", "1440", "1440x", "x900", "0x900", "1440x-1", "wide x tall"] {
            assert_eq!(PanelScreen::parse(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_screen_change_refits_the_list_from_the_new_screens_room() {
        use dupin_core::Rows;
        let fit = |value: &str| {
            PanelScreen::parse(value)
                .unwrap()
                .list_fit(680, Rows::Auto, 52.0, Position::Top)
        };
        let small = fit("1440x900");
        let large = fit("1728x2560");
        assert_ne!(small, large);
        assert!(large.budget > small.budget);
    }

    #[test]
    fn the_bottom_position_mirrors_the_top_from_the_visible_frames_bottom() {
        let frame = rect(100.0, -900.0, 1440.0, 900.0);
        let visible = rect(160.0, -850.0, 1380.0, 820.0);
        assert_eq!(panel_edge(Position::Bottom), ScreenEdge::Bottom);
        assert_eq!(panel_edge(Position::Top), ScreenEdge::Top);
        assert_eq!(panel_edge(Position::Center), ScreenEdge::Top);
        assert_eq!(resize_anchor(Position::Bottom), ResizeAnchor::Bottom);
        assert_eq!(resize_anchor(Position::Top), ResizeAnchor::TopLeft);
        assert_eq!(resize_anchor(Position::Center), ResizeAnchor::TopLeft);
        assert_eq!(
            panel_offsets(frame, visible, 680, Position::Bottom),
            offsets(410.0, 230.0, 576.0)
        );
        let short = rect(-800.0, 200.0, 800.0, 120.0);
        assert_eq!(
            panel_offsets(short, short, 680, Position::Bottom),
            offsets(60.0, 56.0, 0.0)
        );
    }

    #[test]
    fn the_panel_room_holds_the_field_and_the_list() {
        let frame = rect(100.0, -900.0, 1440.0, 900.0);
        let visible = rect(160.0, -850.0, 1380.0, 820.0);
        let short = rect(-800.0, 200.0, 800.0, 120.0);
        let screen = PanelScreen { frame, visible };
        let short = PanelScreen {
            frame: short,
            visible: short,
        };
        for (position, room, short_room) in [
            (Position::Center, None, None),
            (Position::Top, Some(640.0), Some(64.0)),
            (Position::Bottom, Some(640.0), Some(64.0)),
        ] {
            for (screen, expected) in [(screen, room), (short, short_room)] {
                assert_eq!(screen.panel_room(680, position), expected, "{position:?}");
            }
        }
    }

    #[test]
    fn a_taller_display_leaves_the_list_more_room() {
        let short = rect(0.0, 0.0, 1440.0, 900.0);
        let tall = rect(0.0, 0.0, 2560.0, 1440.0);
        for position in [Position::Center, Position::Top, Position::Bottom] {
            let short = panel_offsets(short, short, 680, position).list_room;
            let tall = panel_offsets(tall, tall, 680, position).list_room;
            assert!(tall > short, "{position:?}: {tall} <= {short}");
        }
    }
}
