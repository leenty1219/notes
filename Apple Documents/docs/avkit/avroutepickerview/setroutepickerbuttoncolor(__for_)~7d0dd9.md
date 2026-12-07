---
title: "setRoutePickerButtonColor(_:for:)"
path: /documentation/avkit/avroutepickerview/setroutepickerbuttoncolor(_:for:)
url: https://developer.apple.com/documentation/avkit/avroutepickerview/setroutepickerbuttoncolor(_:for:)
kind: method
module: AVKit
platforms: "macOS 10.15+"
---

# setRoutePickerButtonColor(_:for:)

*Instance Method*

Sets the route picker button color for the specified state.

**Availability:** macOS 10.15+

```swift
func setRoutePickerButtonColor(_ color: NSColor?, for state: AVRoutePickerView.ButtonState)
```

## Parameters

- `color`: The route picker button color to set.
- `state`: The button state.

## See Also

### Configuring the route picker view

- [`activeTintColor`](activetintcolor.md) — The view’s tint color when AirPlay is active.
- [`isRoutePickerButtonBordered`](isroutepickerbuttonbordered.md) — A Boolean value that indicates whether the route picker button has a border.
- [`prioritizesVideoDevices`](prioritizesvideodevices.md) — A Boolean value that indicates whether the route picker sorts video output devices to the top of the list.
- [`routePickerButtonStyle`](routepickerbuttonstyle.md) — The button style for the route picker.
- [`AVRoutePickerViewButtonStyle`](../avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
- [`routePickerButtonColor(for:)`](routepickerbuttoncolor(for_)~0708e7.md) — Returns the color of the picker button for the specified state.
- [`AVRoutePickerView.ButtonState`](buttonstate.md) — Constants that describe the available button states.
