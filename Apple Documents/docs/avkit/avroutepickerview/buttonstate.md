---
title: "AVRoutePickerView.ButtonState"
path: /documentation/avkit/avroutepickerview/buttonstate
url: https://developer.apple.com/documentation/avkit/avroutepickerview/buttonstate
kind: enum
module: AVKit
platforms: "macOS 10.15+"
---

# AVRoutePickerView.ButtonState

*Enumeration*

Constants that describe the available button states.

**Availability:** macOS 10.15+

```swift
enum ButtonState
```

## Topics

### Creating a button state

- [`init(rawValue:)`](buttonstate/init(rawvalue_)~856649.md)

### Button states

- [`AVRoutePickerView.ButtonState.normal`](buttonstate/normal.md) — The normal, or default, button state.
- [`AVRoutePickerView.ButtonState.normalHighlighted`](buttonstate/normalhighlighted.md) — The highlighted button state when a mouse-down event occurs inside the button.
- [`AVRoutePickerView.ButtonState.active`](buttonstate/active.md) — The button state when AirPlay is active.
- [`AVRoutePickerView.ButtonState.activeHighlighted`](buttonstate/activehighlighted.md) — The highlighted button state when AirPlay is active.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring the route picker view

- [`activeTintColor`](activetintcolor.md) — The view’s tint color when AirPlay is active.
- [`isRoutePickerButtonBordered`](isroutepickerbuttonbordered.md) — A Boolean value that indicates whether the route picker button has a border.
- [`prioritizesVideoDevices`](prioritizesvideodevices.md) — A Boolean value that indicates whether the route picker sorts video output devices to the top of the list.
- [`routePickerButtonStyle`](routepickerbuttonstyle.md) — The button style for the route picker.
- [`AVRoutePickerViewButtonStyle`](../avroutepickerviewbuttonstyle.md) — Constants that define the button styles a route picker view supports.
- [`routePickerButtonColor(for:)`](routepickerbuttoncolor(for_)~0708e7.md) — Returns the color of the picker button for the specified state.
- [`setRoutePickerButtonColor(_:for:)`](setroutepickerbuttoncolor(__for_)~7d0dd9.md) — Sets the route picker button color for the specified state.
