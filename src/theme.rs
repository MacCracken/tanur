//! AGNOS theme integration.

/// Apply AGNOS theme to the egui context.
pub fn apply_agnos_theme(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();

    // Dark theme base
    style.visuals = egui::Visuals::dark();

    // AGNOS accent color (teal-ish)
    let accent = egui::Color32::from_rgb(0, 188, 212);
    style.visuals.selection.bg_fill = accent;
    style.visuals.hyperlink_color = accent;

    // Slightly rounded widgets
    let corner_radius = egui::CornerRadius::same(4);
    style.visuals.widgets.noninteractive.corner_radius = corner_radius;
    style.visuals.widgets.inactive.corner_radius = corner_radius;
    style.visuals.widgets.active.corner_radius = corner_radius;
    style.visuals.widgets.hovered.corner_radius = corner_radius;

    ctx.set_style(style);
}

#[cfg(test)]
mod tests {
    #[test]
    fn theme_module_exists() {
        // Theme requires egui context — just verify module compiles
        assert!(true);
    }
}
