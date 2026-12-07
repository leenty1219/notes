---
title: "bouncy(duration:extraBounce:)"
path: /documentation/swiftui/animation/bouncy(duration:extrabounce:)
url: https://developer.apple.com/documentation/swiftui/animation/bouncy(duration:extrabounce:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# bouncy(duration:extraBounce:)

*Type Method*

A spring animation with a predefined duration and higher amount of bounce that can be tuned.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) static func bouncy(duration: TimeInterval = 0.5, extraBounce: Double = 0.0) -> Animation
```

## Parameters

- `duration`: The perceptual duration, which defines the pace of the spring. This is approximately equal to the settling duration, but for very bouncy springs, will be the duration of the period of oscillation for the spring.
- `extraBounce`: How much additional bounce should be added to the base bounce of 0.3.

## See Also

### Getting built-in spring animations

- [`bouncy`](bouncy.md) — A spring animation with a predefined duration and higher amount of bounce.
- [`smooth`](smooth.md) — A smooth spring animation with a predefined duration and no bounce.
- [`smooth(duration:extraBounce:)`](smooth(duration_extrabounce_)~f5f6f4.md) — A smooth spring animation with a predefined duration and no bounce that can be tuned.
- [`snappy`](snappy.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy.
- [`snappy(duration:extraBounce:)`](snappy(duration_extrabounce_)~2ee2de.md) — A spring animation with a predefined duration and small amount of bounce that feels more snappy and can be tuned.
