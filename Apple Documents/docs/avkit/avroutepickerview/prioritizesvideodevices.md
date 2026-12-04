---
title: "prioritizesVideoDevices"
path: /documentation/avkit/avroutepickerview/prioritizesvideodevices
url: https://developer.apple.com/documentation/avkit/avroutepickerview/prioritizesvideodevices
kind: property
module: AVKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+"
---

# prioritizesVideoDevices

*Instance Property*

A Boolean value that indicates whether the route picker sorts video output devices to the top of the list.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+

```swift
var prioritizesVideoDevices: Bool { get set }
```

## Discussion

The default value is `false`.

## See Also

### Configuring the route picker view

- [`activeTintColor`](activetintcolor.md) — The view’s tint color when AirPlay is active.
- [`isRoutePickerButtonBordered`](isroutepickerbuttonbordered.md) — A Boolean value that indicates whether the route picker button has a border.
- [`routePickerButtonStyle`](routepickerbuttonstyle.md) — The button style for the route picker.
- [`AVRoutePickerViewButtonStyle`](../avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
- [`routePickerButtonColor(for:)`](routepickerbuttoncolor(for_)~0708e7.md) — Returns the color of the picker button for the specified state.
- [`setRoutePickerButtonColor(_:for:)`](setroutepickerbuttoncolor(__for_)~7d0dd9.md) — Sets the route picker button color for the specified state.
- [`AVRoutePickerView.ButtonState`](buttonstate.md) — Constants that describe the available button states.
