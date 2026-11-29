//! Small UI helpers shared by every page.

use gpui::prelude::*;
use gpui::{
    AnyElement, ClickEvent, Div, ElementId, FontWeight, Hsla, ImageSource, IntoElement,
    SharedString, Svg, Window, div, img, px, rgba, svg,
};

use crate::theme;

pub fn color(value: u32) -> Hsla {
    rgba(value).into()
}

pub fn font(weight: f32) -> FontWeight {
    FontWeight(weight)
}

pub fn icon(path: impl Into<SharedString>, size: f32, tint: u32) -> Svg {
    svg()
        .path(path.into())
        .size(px(size))
        .text_color(color(tint))
}

pub fn piece_image(source: impl Into<ImageSource>, size: f32) -> impl IntoElement {
    img(source).w(px(size)).h(px(size))
}

pub fn text(value: impl Into<SharedString>, size: f32, tint: u32) -> Div {
    div()
        .text_size(px(size))
        .text_color(color(tint))
        .child(value.into())
}

pub fn medium(value: impl Into<SharedString>, size: f32, tint: u32) -> Div {
    text(value, size, tint).font_weight(font(theme::FONT_WEIGHT_MEDIUM))
}

pub fn bold(value: impl Into<SharedString>, size: f32, tint: u32) -> Div {
    text(value, size, tint).font_weight(font(theme::FONT_WEIGHT_BOLD))
}

pub fn dimmed(value: impl Into<SharedString>, size: f32) -> Div {
    text(value, size, theme::COLOR_TEXT_DIMMED)
}

pub struct ButtonStyle {
    pub bg: u32,
    pub hover: u32,
    pub label: u32,
    pub border: Option<u32>,
}

pub fn button_style(primary: bool) -> ButtonStyle {
    if primary {
        ButtonStyle {
            bg: theme::COLOR_PRIMARY_LIGHT_BG,
            hover: theme::COLOR_PRIMARY_LIGHT_HOVER,
            label: theme::COLOR_PRIMARY_TEXT,
            border: None,
        }
    } else {
        ButtonStyle {
            bg: theme::COLOR_BG_SURFACE_ACTIVE,
            hover: theme::COLOR_TEXT_DISABLED,
            label: theme::COLOR_TEXT_PRIMARY,
            border: None,
        }
    }
}

/// A filled or light button with a hover state; the caller supplies the click handler.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let style = button_style(primary);
    let mut element = div()
        .id(id.into())
        .h(px(theme::SIZE_BUTTON_HEIGHT))
        .w_full()
        .px(px(theme::SPACE_SM))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme::RADIUS_BUTTON))
        .bg(color(style.bg))
        .hover(move |this| this.bg(color(style.hover)))
        .cursor_pointer()
        .text_size(px(theme::FONT_SIZE_SM))
        .font_weight(font(theme::FONT_WEIGHT_MEDIUM))
        .text_color(color(style.label))
        .child(label.into())
        .on_click(on_click);
    if let Some(border) = style.border {
        element = element.border_1().border_color(color(border));
    }
    element.into_any_element()
}

/// A compact button used in toolbars and modal footers.
pub fn small_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    primary: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    let style = button_style(primary);
    div()
        .id(id.into())
        .h(px(theme::SIZE_INPUT_HEIGHT))
        .px(px(theme::SPACE_SM))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme::RADIUS_INPUT))
        .bg(color(style.bg))
        .hover(move |this| this.bg(color(style.hover)))
        .cursor_pointer()
        .text_size(px(theme::FONT_SIZE_SM))
        .text_color(color(style.label))
        .child(label.into())
        .on_click(on_click)
        .into_any_element()
}

pub fn icon_button(
    id: impl Into<ElementId>,
    path: impl Into<SharedString>,
    size: f32,
    tint: u32,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id.into())
        .size(px(theme::SIZE_CONTROLS_WIDTH))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(theme::RADIUS_INPUT))
        .cursor_pointer()
        .hover(|this| this.bg(color(theme::COLOR_BG_SURFACE_ACTIVE)))
        .child(icon(path, size, tint))
        .on_click(on_click)
        .into_any_element()
}

pub fn card(id: impl Into<ElementId>) -> gpui::Stateful<Div> {
    div()
        .id(id.into())
        .bg(color(theme::COLOR_BG_SURFACE))
        .border_1()
        .border_color(color(theme::COLOR_BORDER_DEFAULT))
        .rounded(px(theme::RADIUS_CARD))
}

pub fn page_title(title: &str) -> Div {
    div()
        .text_size(px(theme::FONT_SIZE_TITLE))
        .font_weight(font(theme::FONT_WEIGHT_BOLD))
        .text_color(color(theme::COLOR_TEXT_BRIGHT))
        .child(title.to_string())
}

/// A simple single-line field. It is rendered read-only here; typing is routed
/// through the window key handler so the value stays in the owning view.
pub fn field(value: &str, placeholder: &str, focused: bool, width: f32) -> AnyElement {
    let empty = value.is_empty();
    let shown: SharedString = if empty {
        placeholder.to_string().into()
    } else {
        value.to_string().into()
    };
    let tint = if empty {
        theme::COLOR_TEXT_DISABLED
    } else {
        theme::COLOR_TEXT_PRIMARY
    };
    let mut element = div()
        .h(px(theme::SIZE_INPUT_HEIGHT))
        .w(px(width))
        .px(px(theme::SPACE_SM))
        .flex()
        .items_center()
        .rounded(px(theme::RADIUS_INPUT))
        .bg(color(theme::COLOR_BG_BASE))
        .border_1()
        .border_color(color(if focused {
            theme::COLOR_PRIMARY_FILLED
        } else {
            theme::COLOR_BORDER_DEFAULT
        }))
        .text_size(px(theme::FONT_SIZE_SM))
        .text_color(color(tint))
        .font_family(theme::FONT_FAMILY)
        .cursor(gpui::CursorStyle::IBeam)
        .child(shown);
    if focused && !empty {
        element = element.child(
            div()
                .w(px(theme::SIZE_DIVIDER))
                .h(px(theme::FONT_SIZE_SM))
                .bg(color(theme::COLOR_TEXT_PRIMARY)),
        );
    }
    element.into_any_element()
}

pub fn divider() -> Div {
    div()
        .h(px(theme::SIZE_DIVIDER))
        .w_full()
        .bg(color(theme::COLOR_BORDER_SUBTLE))
}

pub fn eval_color(score: f32) -> u32 {
    if score >= 0.0 {
        theme::COLOR_EVAL_WHITE
    } else {
        theme::COLOR_EVAL_BLACK
    }
}

pub fn format_eval(cp: i32) -> String {
    format!("{:+.2}", cp as f32 / 100.0)
}

/// Clamp a value into 0..1.
pub fn unit(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}
