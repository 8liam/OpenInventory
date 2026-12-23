use crate::harness::gallery::{Gallery, WINDOW};
use crate::harness::{Probe, Screen, Stage, Start};
use crate::parts::PartShot;
use crate::states::Shot;
use gpui::{HeadlessAppContext, PlatformTextSystem, TestAppContext, TextRenderingMode};
use image::RgbaImage;
use oi_ui::app::fonts;
use oi_ui::assets::Assets;
use std::error::Error;
use std::rc::Rc;
use std::sync::Arc;

/// Draws the app with the platform's own text and graphics, into memory. Where there is no graphics
/// card, a Vulkan driver that runs on the processor does.
pub struct Studio {
    text: Arc<dyn PlatformTextSystem>,
}

impl Studio {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let text = gpui_platform::current_platform(true).text_system();
        text.add_fonts(fonts())?;
        Ok(Self { text })
    }

    pub fn context(&self) -> TestAppContext {
        let headless = HeadlessAppContext::with_platform(
            Arc::clone(&self.text),
            Arc::new(Assets),
            gpui_platform::current_headless_renderer,
        );
        // Only this context can draw, and only the test context can find and click things. They
        // agree on everything that matters once they share the app and its executors.
        let mut cx = TestAppContext::single();
        cx.app = Rc::clone(&headless.app);
        cx.background_executor = headless.background_executor.clone();
        cx.foreground_executor = headless.foreground_executor.clone();
        // Without coloured edges, so that the pictures are the same on every machine.
        cx.update(|cx| cx.set_text_rendering_mode(TextRenderingMode::Grayscale));
        cx
    }

    pub fn shoot(&self, shot: &Shot<'_>) -> Result<RgbaImage, Box<dyn Error>> {
        let mut cx = self.context();
        let start = Start {
            scenario: shot.state.scenario,
            account: shot.state.account,
            settings: &shot.settings(),
            window: shot.window(),
        };
        let mut screen = Screen::waiting(&start, &mut cx);
        screen.cx.simulate_scale_factor_change(1.0);
        let state = screen.settled_state();
        screen.host.answers.set(shot.state.answers);
        (shot.state.arrange)(&screen);
        screen.open_page(shot.state.route);
        screen.show(&state);
        (shot.state.prepare)(&mut screen);
        picture(&mut screen)
    }

    pub fn shoot_part(&self, shot: &PartShot) -> Result<RgbaImage, Box<dyn Error>> {
        let mut cx = self.context();
        let mut stage = Stage::new(WINDOW, shot.scheme, &mut cx, Gallery::new);
        stage.cx.simulate_scale_factor_change(1.0);
        stage.settle();
        (shot.prepare)(&mut stage);
        picture(&mut stage)
    }
}

pub fn picture(probe: &mut Probe) -> Result<RgbaImage, Box<dyn Error>> {
    Ok(probe.cx.update(|window, _| window.render_to_image())?)
}
