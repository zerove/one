// Inert zero-value event carriers for HtmlEventConverter methods whose
// event types the tests never dispatch. The trait signatures return
// concrete data (no Result), so the previous panicking stubs are replaced
// with these carriers: a mis-dispatch yields zero values and the test's
// own assertions fail with context instead of a converter panic.
// Included via include! from interactions.rs / overlay_keyboard.rs,
// which must already import the geometry / point-interaction names used
// below (both files do).

struct TestAnimationData;
impl dioxus::html::HasAnimationData for TestAnimationData {
    fn animation_name(&self) -> String {
        String::new()
    }
    fn pseudo_element(&self) -> String {
        String::new()
    }
    fn elapsed_time(&self) -> f32 {
        0.0
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestCancelData;
impl dioxus::html::HasCancelData for TestCancelData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestClipboardData;
impl dioxus::html::HasClipboardData for TestClipboardData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestCompositionData;
impl dioxus::html::HasCompositionData for TestCompositionData {
    fn data(&self) -> String {
        String::new()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestImageData;
impl dioxus::html::HasImageData for TestImageData {
    fn load_error(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestMediaData;
impl dioxus::html::HasMediaData for TestMediaData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestSelectionData;
impl dioxus::html::HasSelectionData for TestSelectionData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestToggleData;
impl dioxus::html::HasToggleData for TestToggleData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestResizeData;
impl dioxus::html::HasResizeData for TestResizeData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestVisibleData;
impl dioxus::html::HasVisibleData for TestVisibleData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestTransitionData;
impl dioxus::html::HasTransitionData for TestTransitionData {
    fn property_name(&self) -> String {
        String::new()
    }
    fn pseudo_element(&self) -> String {
        String::new()
    }
    fn elapsed_time(&self) -> f32 {
        0.0
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestScrollData;
impl dioxus::html::HasScrollData for TestScrollData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn scroll_top(&self) -> f64 {
        0.0
    }
    fn scroll_left(&self) -> f64 {
        0.0
    }
    fn scroll_width(&self) -> i32 {
        0
    }
    fn scroll_height(&self) -> i32 {
        0
    }
    fn client_width(&self) -> i32 {
        0
    }
    fn client_height(&self) -> i32 {
        0
    }
}
struct TestPointerData;
impl dioxus::html::ModifiersInteraction for TestPointerData {
    fn modifiers(&self) -> dioxus::html::Modifiers {
        dioxus::html::Modifiers::empty()
    }
}
impl dioxus::html::InteractionLocation for TestPointerData {
    fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
        dioxus::html::geometry::ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
        dioxus::html::geometry::ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
        dioxus::html::geometry::PagePoint::new(0.0, 0.0)
    }
}
impl dioxus::html::InteractionElementOffset for TestPointerData {
    fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
        dioxus::html::geometry::ElementPoint::new(0.0, 0.0)
    }
    fn coordinates(&self) -> dioxus::html::geometry::Coordinates {
        dioxus::html::geometry::Coordinates::new(
            self.screen_coordinates(),
            self.client_coordinates(),
            self.element_coordinates(),
            self.page_coordinates(),
        )
    }
}
impl dioxus::html::PointerInteraction for TestPointerData {
    fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
        None
    }
    fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
        dioxus::html::input_data::MouseButtonSet::new()
    }
}
impl dioxus::html::HasPointerData for TestPointerData {
    fn pointer_id(&self) -> i32 {
        0
    }
    fn width(&self) -> f64 {
        0.0
    }
    fn height(&self) -> f64 {
        0.0
    }
    fn pressure(&self) -> f32 {
        0.0
    }
    fn tangential_pressure(&self) -> f32 {
        0.0
    }
    fn tilt_x(&self) -> i32 {
        0
    }
    fn tilt_y(&self) -> i32 {
        0
    }
    fn twist(&self) -> i32 {
        0
    }
    fn pointer_type(&self) -> String {
        String::new()
    }
    fn is_primary(&self) -> bool {
        false
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestTouchData;
impl dioxus::html::ModifiersInteraction for TestTouchData {
    fn modifiers(&self) -> dioxus::html::Modifiers {
        dioxus::html::Modifiers::empty()
    }
}
impl dioxus::html::HasTouchData for TestTouchData {
    fn touches(&self) -> Vec<dioxus::html::TouchPoint> {
        Vec::new()
    }
    fn touches_changed(&self) -> Vec<dioxus::html::TouchPoint> {
        Vec::new()
    }
    fn target_touches(&self) -> Vec<dioxus::html::TouchPoint> {
        Vec::new()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestNativeTransfer;
impl dioxus::html::NativeDataTransfer for TestNativeTransfer {
    fn get_data(&self, _format: &str) -> Option<String> {
        None
    }
    fn set_data(&self, _format: &str, _data: &str) -> Result<(), String> {
        Ok(())
    }
    fn clear_data(&self, _format: Option<&str>) -> Result<(), String> {
        Ok(())
    }
    fn effect_allowed(&self) -> String {
        String::new()
    }
    fn set_effect_allowed(&self, _effect: &str) {}
    fn drop_effect(&self) -> String {
        String::new()
    }
    fn set_drop_effect(&self, _effect: &str) {}
    fn files(&self) -> Vec<dioxus::html::FileData> {
        Vec::new()
    }
}
struct TestDragData;
impl dioxus::html::ModifiersInteraction for TestDragData {
    fn modifiers(&self) -> dioxus::html::Modifiers {
        dioxus::html::Modifiers::empty()
    }
}
impl dioxus::html::InteractionLocation for TestDragData {
    fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
        dioxus::html::geometry::ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
        dioxus::html::geometry::ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
        dioxus::html::geometry::PagePoint::new(0.0, 0.0)
    }
}
impl dioxus::html::InteractionElementOffset for TestDragData {
    fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
        dioxus::html::geometry::ElementPoint::new(0.0, 0.0)
    }
    fn coordinates(&self) -> dioxus::html::geometry::Coordinates {
        dioxus::html::geometry::Coordinates::new(
            self.screen_coordinates(),
            self.client_coordinates(),
            self.element_coordinates(),
            self.page_coordinates(),
        )
    }
}
impl dioxus::html::PointerInteraction for TestDragData {
    fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
        None
    }
    fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
        dioxus::html::input_data::MouseButtonSet::new()
    }
}
impl dioxus::html::HasMouseData for TestDragData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
impl dioxus::html::HasFileData for TestDragData {
    fn files(&self) -> Vec<dioxus::html::FileData> {
        Vec::new()
    }
}
impl dioxus::html::HasDataTransferData for TestDragData {
    fn data_transfer(&self) -> dioxus::html::DataTransfer {
        dioxus::html::DataTransfer::new(TestNativeTransfer)
    }
}
impl dioxus::html::HasDragData for TestDragData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
struct TestWheelData;
impl dioxus::html::ModifiersInteraction for TestWheelData {
    fn modifiers(&self) -> dioxus::html::Modifiers {
        dioxus::html::Modifiers::empty()
    }
}
impl dioxus::html::InteractionLocation for TestWheelData {
    fn client_coordinates(&self) -> dioxus::html::geometry::ClientPoint {
        dioxus::html::geometry::ClientPoint::new(0.0, 0.0)
    }
    fn screen_coordinates(&self) -> dioxus::html::geometry::ScreenPoint {
        dioxus::html::geometry::ScreenPoint::new(0.0, 0.0)
    }
    fn page_coordinates(&self) -> dioxus::html::geometry::PagePoint {
        dioxus::html::geometry::PagePoint::new(0.0, 0.0)
    }
}
impl dioxus::html::InteractionElementOffset for TestWheelData {
    fn element_coordinates(&self) -> dioxus::html::geometry::ElementPoint {
        dioxus::html::geometry::ElementPoint::new(0.0, 0.0)
    }
    fn coordinates(&self) -> dioxus::html::geometry::Coordinates {
        dioxus::html::geometry::Coordinates::new(
            self.screen_coordinates(),
            self.client_coordinates(),
            self.element_coordinates(),
            self.page_coordinates(),
        )
    }
}
impl dioxus::html::PointerInteraction for TestWheelData {
    fn trigger_button(&self) -> Option<dioxus::html::input_data::MouseButton> {
        None
    }
    fn held_buttons(&self) -> dioxus::html::input_data::MouseButtonSet {
        dioxus::html::input_data::MouseButtonSet::new()
    }
}
impl dioxus::html::HasMouseData for TestWheelData {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
impl dioxus::html::HasWheelData for TestWheelData {
    fn delta(&self) -> dioxus::html::geometry::WheelDelta {
        dioxus::html::geometry::WheelDelta::pixels(0.0, 0.0, 0.0)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Rebuild a Key without calling Clone on the enum (Character holds a String).
fn stub_key(key: &Key) -> Key {
    if let Key::Character(s) = key {
        Key::Character(s.to_string())
    } else {
        key.to_string().parse().unwrap_or(Key::Unidentified)
    }
}
