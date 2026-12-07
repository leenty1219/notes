---
title: "AVRoutePickerViewButtonStyle"
path: /documentation/avkit/avroutepickerviewbuttonstyle
url: https://developer.apple.com/documentation/avkit/avroutepickerviewbuttonstyle
kind: enum
module: AVKit
platforms: "tvOS 11.0+"
---

# AVRoutePickerViewButtonStyle

*Enumeration*

Constants that define the button styles a route picker view supports.

**Availability:** tvOS 11.0+

```swift
enum AVRoutePickerViewButtonStyle
```

## Topics

### Creating a button style

- [`init(rawValue:)`](avroutepickerviewbuttonstyle/init(rawvalue_)~856649.md)

### Button styles

- [`AVRoutePickerViewButtonStyle.custom`](avroutepickerviewbuttonstyle/custom.md) — A custom button style.
- [`AVRoutePickerViewButtonStyle.plain`](avroutepickerviewbuttonstyle/plain.md) — A plain button style.
- [`AVRoutePickerViewButtonStyle.system`](avroutepickerviewbuttonstyle/system.md) — A system-defined button style.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Route selection

- [`AVRoutePickerView`](avroutepickerview.md) — A view that presents a list of nearby media receivers.
- [`AVRoutePickerViewDelegate`](avroutepickerviewdelegate.md) — A protocol that defines the methods to adopt to respond to route picker view presentation events.
