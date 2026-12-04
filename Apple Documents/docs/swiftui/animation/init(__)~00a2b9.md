---
title: "init(_:)"
path: /documentation/swiftui/animation/init(_:)
url: https://developer.apple.com/documentation/swiftui/animation/init(_:)
kind: init
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# init(_:)

*Initializer*

Create an `Animation` that contains the specified custom animation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
init<A>(_ base: A) where A : CustomAnimation
```

## See Also

### Creating custom animations

- [`timingCurve(_:duration:)`](timingcurve(__duration_)~a3f4d1.md) — Creates a new animation with speed controlled by the given curve.
- [`timingCurve(_:_:_:_:duration:)`](timingcurve(________duration_)~8eed16.md) — An animation created from a cubic Bézier timing curve.
