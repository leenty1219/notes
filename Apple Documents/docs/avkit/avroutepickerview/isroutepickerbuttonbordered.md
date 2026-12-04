---
title: "isRoutePickerButtonBordered"
path: /documentation/avkit/avroutepickerview/isroutepickerbuttonbordered
url: https://developer.apple.com/documentation/avkit/avroutepickerview/isroutepickerbuttonbordered
kind: property
module: AVKit
platforms: "macOS 10.15+"
---

# isRoutePickerButtonBordered

*Instance Property*

A Boolean value that indicates whether the route picker button has a border.

**Availability:** macOS 10.15+

```swift
var isRoutePickerButtonBordered: Bool { get set }
```

## Discussion

The default value is `true`.

## See Also

### Configuring the route picker view

- [`activeTintColor`](activetintcolor.md) — The view’s tint color when AirPlay is active.
- [`prioritizesVideoDevices`](prioritizesvideodevices.md) — A Boolean value that indicates whether the route picker sorts video output devices to the top of the list.
- [`routePickerButtonStyle`](routepickerbuttonstyle.md) — The button style for the route picker.
- [`AVRoutePickerViewButtonStyle`](../avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
- [`routePickerButtonColor(for:)`](routepickerbuttoncolor(for_)~0708e7.md) — Returns the color of the picker button for the specified state.
- [`setRoutePickerButtonColor(_:for:)`](setroutepickerbuttoncolor(__for_)~7d0dd9.md) — Sets the route picker button color for the specified state.
- [`AVRoutePickerView.ButtonState`](buttonstate.md) — Constants that describe the available button states.
