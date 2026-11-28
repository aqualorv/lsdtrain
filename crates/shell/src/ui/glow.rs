//! The two slow lights behind the page: a drifting violet haze and the hairline under the title bar.
//!
//! Each is its own entity: an animation asks for a frame of the view it is drawn in, so one inside the page
//! would redraw the whole page sixty times a second.

use std::time::Duration;

use gpui_kit::{Animation, AnimationExt, Context, IntoElement, Render, Window, div, linear_color_stop, linear_gradient, prelude::*, px};

use super::theme::*;

/// Which light a `Glow` is.
#[derive(Clone, Copy)]
pub enum Light {
    /// A haze that turns behind everything, under the grid.
    Haze,
    /// A 2 px line on the title bar's lower edge whose gradient turns, violet melting into pink.
    Aurora,
}

pub struct Glow(Light);

impl Glow {
    pub fn new(light: Light) -> Self {
        Self(light)
    }
}

impl Render for Glow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        match self.0 {
            Light::Haze => div()
                .absolute()
                .top_0()
                .left_0()
                .size_full()
                .with_animation("haze", Animation::new(Duration::from_secs(28)).repeat(), |haze, t| {
                    let (violet, clear) = (linear_color_stop(alpha(0x7C3AED, 0.16), 0.), linear_color_stop(alpha(GLOW, 0.), 0.65));
                    haze.bg(linear_gradient(t * 360., violet, clear))
                })
                .into_any_element(),
            Light::Aurora => div()
                .absolute()
                .top(px(51.))
                .left_0()
                .w_full()
                .h(px(2.))
                .with_animation("aurora", Animation::new(Duration::from_secs(7)).repeat(), |strip, t| {
                    let (clear, lit) = (linear_color_stop(alpha(GLOW, 0.), 0.), linear_color_stop(alpha(GLOW, 0.9), 0.5));
                    strip.bg(linear_gradient(t * 360., clear, lit))
                })
                .into_any_element(),
        }
    }
}
