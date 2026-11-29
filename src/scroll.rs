//! Scrolling that actually moves. `Overflow::scroll_y()` only clips its
//! content: nothing in Bevy moves it by itself, so a screen that is taller
//! than the window would simply be unreachable below the fold. Screens mark
//! their scroll container with `ScrollArea`; this plugin drives it with the
//! mouse wheel or trackpad (bevy_ui_widgets' observer) and with a finger or
//! mouse drag (`PointerDrag` bubbles from the entity the drag started on to
//! its ancestors, so dragging over text reaches the container).
//!
//! A drag that starts on a button still activates it (`ActivateOnPress`);
//! marking a screen with buttons is safe, because scrolling only adds
//! movement to drags that were already going somewhere.

use bevy::picking::events::PointerDrag;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, OverflowAxis, ScrollPosition};
use bevy_ui_widgets::ScrollArea;

pub struct ScrollPlugin;

impl Plugin for ScrollPlugin {
    fn build(&self, app: &mut App) {
        // UiWidgetsPlugins already installs wheel and trackpad scrolling.
        app.add_observer(drag_scroll);
    }
}

/// Scrolls the dragged entity's `ScrollArea`, clamped to the content, so a
/// finger or mouse drag moves the content the way a touch screen user
/// expects: dragging down moves the content down.
fn drag_scroll(
    mut drag: On<PointerDrag>,
    mut areas: Query<(&Node, &ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
) {
    let Ok((node, computed, mut position)) = areas.get_mut(drag.entity) else {
        return;
    };
    drag.propagate(false);
    if node.overflow.y != OverflowAxis::Scroll {
        return;
    }
    let visible = computed.size() * computed.inverse_scale_factor;
    let content = computed.content_size() * computed.inverse_scale_factor;
    let max = (content.y - visible.y).max(0.0);
    position.y = (position.y - drag.delta.y).clamp(0.0, max);
}
