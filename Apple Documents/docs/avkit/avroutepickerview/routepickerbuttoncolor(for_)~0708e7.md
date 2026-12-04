---
title: "routePickerButtonColor(for:)"
path: /documentation/avkit/avroutepickerview/routepickerbuttoncolor(for:)
url: https://developer.apple.com/documentation/avkit/avroutepickerview/routepickerbuttoncolor(for:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# routePickerButtonColor(for:)

*Instance Method*

Returns the color of the picker button for the specified state.

**Availability:** macOS 10.15+

```swift
func routePickerButtonColor(for state: AVRoutePickerView.ButtonState) -> NSColor
```

## Parameters

- `state`: The button state.

## Return Value

A color value for the specified state.

## See Also

### Configuring the route picker view

- [`activeTintColor`](activetintcolor.md) — The view’s tint color when AirPlay is active.
- [`isRoutePickerButtonBordered`](isroutepickerbuttonbordered.md) — A Boolean value that indicates whether the route picker button has a border.
- [`prioritizesVideoDevices`](prioritizesvideodevices.md) — A Boolean value that indicates whether the route picker sorts video output devices to the top of the list.
- [`routePickerButtonStyle`](routepickerbuttonstyle.md) — The button style for the route picker.
- [`AVRoutePickerViewButtonStyle`](../avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
- [`setRoutePickerButtonColor(_:for:)`](setroutepickerbuttoncolor(__for_)~7d0dd9.md) — Sets the route picker button color for the specified state.
- [`AVRoutePickerView.ButtonState`](buttonstate.md) — Constants that describe the available button states.
