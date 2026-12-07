---
title: "timingCurve(_:duration:)"
path: /documentation/swiftui/animation/timingcurve(_:duration:)
url: https://developer.apple.com/documentation/swiftui/animation/timingcurve(_:duration:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# timingCurve(_:duration:)

*Type Method*

Creates a new animation with speed controlled by the given curve.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
static func timingCurve(_ curve: UnitCurve, duration: TimeInterval) -> Animation
```

## Parameters

- `curve`: A curve that describes the speed of the animation over its duration.
- `duration`: The duration of the animation, in seconds.

## See Also

### Creating custom animations

- [`init(_:)`](init(__)~00a2b9.md) — Create an `Animation` that contains the specified custom animation.
- [`timingCurve(_:_:_:_:duration:)`](timingcurve(________duration_)~8eed16.md) — An animation created from a cubic Bézier timing curve.
