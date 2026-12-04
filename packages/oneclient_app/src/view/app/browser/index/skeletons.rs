use super::*;

use freya::animation::{AnimNum, Ease, Function, OnCreation, OnFinish, use_animation};

use crate::theme::{colors, rounded};
use crate::ui::border_all_color;

fn skeleton_block(width: Size, height: f32) -> impl IntoElement {
    rect()
        .width(width)
        .height(Size::px(height))
        .corner_radius(rounded(6.))
        .background(colors::component_bg())
        .into_element()
}

fn use_skeleton_pulse() -> f32 {
    let pulse = use_animation(|conf| {
        conf.on_creation(OnCreation::Run);
        conf.on_finish(OnFinish::reverse());
        AnimNum::new(0.4, 0.9)
            .time(800)
            .ease(Ease::InOut)
            .function(Function::Sine)
    });
    pulse.read().value()
}

fn skeleton_card(pulse: f32) -> Element {
    rect()
        .vertical()
        .width(Size::flex(1.0))
        .height(Size::px(CARD_H))
        .corner_radius(rounded(8.))
        .background(colors::component_bg())
        .border(border_all_color(1., colors::component_border()))
        .overflow(Overflow::Clip)
        .opacity(pulse)
        .child(skeleton_block(Size::fill(), BANNER_H))
        .child(
            rect()
                .position(
                    Position::new_absolute()
                        .top(BANNER_H - CARD_ICON + CARD_ICON_OVERHANG)
                        .left(14.),
                )
                .layer(Layer::Relative(7))
                .child(skeleton_block(Size::px(CARD_ICON), CARD_ICON)),
        )
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .height(Size::flex(1.0))
                .padding(Gaps::new(CARD_ICON_OVERHANG + 6., 14., 12., 14.))
                .spacing(6.)
                .child(skeleton_block(Size::percent(60.), 14.))
                .child(skeleton_block(Size::percent(85.), 10.))
                .child(skeleton_block(Size::fill(), 10.))
                .child(skeleton_block(Size::percent(70.), 10.))
                .child(rect().width(Size::fill()).height(Size::flex(1.0)))
                .child(skeleton_block(Size::px(76.), 28.)),
        )
        .into_element()
}

#[derive(PartialEq)]
pub(super) struct SkeletonListRow;

impl Component for SkeletonListRow {
    fn render(&self) -> impl IntoElement {
        let pulse = use_skeleton_pulse();
        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(LIST_ROW_H))
            .cross_align(Alignment::Center)
            .spacing(12.)
            .padding(Gaps::new_all(10.))
            .corner_radius(rounded(8.))
            .background(colors::component_bg())
            .border(border_all_color(1., colors::component_border()))
            .opacity(pulse)
            .child(skeleton_block(Size::px(48.), 48.))
            .child(
                rect()
                    .vertical()
                    .width(Size::flex(1.0))
                    .spacing(6.)
                    .child(skeleton_block(Size::percent(45.), 14.))
                    .child(skeleton_block(Size::percent(80.), 10.)),
            )
    }
}

/// One pulse per row: the cards mount together so they already breathed in phase,
/// and a single clock replaces one animation task per card
#[derive(PartialEq)]
struct SkeletonGridRow {
    cols: usize,
}

impl Component for SkeletonGridRow {
    fn render(&self) -> impl IntoElement {
        let pulse = use_skeleton_pulse();
        rect()
            .horizontal()
            .width(Size::fill())
            .height(Size::px(CARD_H))
            .spacing(GRID_SPACING)
            .content(Content::Flex)
            .children((0..self.cols).map(|_| skeleton_card(pulse)))
    }
}

pub(super) fn skeleton_grid_row(cols: usize) -> impl IntoElement {
    SkeletonGridRow { cols }.into_element()
}
