---
title: "Gradient.Stop"
path: /documentation/swiftui/gradient/stop
url: https://developer.apple.com/documentation/swiftui/gradient/stop
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Gradient.Stop

*Structure*

One color stop in the gradient.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Stop
```

## Topics

### Creating a gradient stop

- [`init(color:location:)`](stop/init(color_location_)~d56b8b.md) — Creates a color stop with a color and location.

### Configuring a gradient stop

- [`color`](stop/color.md) — The color for the stop.
- [`location`](stop/location.md) — The parametric location of the stop.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a gradient from stops

- [`init(stops:)`](init(stops_)~3f9385.md) — Creates a gradient from an array of color stops.
- [`stops`](stops.md) — The array of color stops.
