---
title: "velocity(value:time:context:)"
path: /documentation/swiftui/animation/velocity(value:time:context:)
url: https://developer.apple.com/documentation/swiftui/animation/velocity(value:time:context:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# velocity(value:time:context:)

*Instance Method*

Calculates the current velocity of the animation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func velocity<V>(value: V, time: TimeInterval, context: AnimationContext<V>) -> V? where V : VectorArithmetic
```

## Return Value

The current velocity of the animation, or `nil` if the velocity isn’t available.
