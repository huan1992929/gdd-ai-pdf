//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The gdd mark, unmodified (AGENTS.md §1.2); the framework draws it through its SVG picture.
const MARK: &[u8] = include_bytes!("../../../../assets/app-icon/gdd-ai-pdf.svg");
/// The gdd wordmark for a light theme.
const LOGO: &[u8] = include_bytes!("../../../../assets/app-icon/gdd-ai-pdf.svg");
/// The gdd wordmark for a dark theme, which the light one would not read on.
const LOGO_WHITE: &[u8] = include_bytes!("../../../../assets/app-icon/gdd-ai-pdf.svg");

/// What the About tab shows: the name, blurb and version, and the mark. No outbound links.
fn info() -> AboutInfo {
    AboutInfo::new(
        "GDD 文档",
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("gdd", MARK))
    .part_of(AboutImage::svg("gdd", LOGO).dark(LOGO_WHITE))
    .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)")
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        crate::dialogs::host::open(self, HostedAbout::new(info(), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_offers_no_outbound_links() {
        assert!(super::info().links.is_empty());
    }
}
