---
title: "shouldMerge(previous:value:time:context:)"
path: /documentation/swiftui/animation/shouldmerge(previous:value:time:context:)
url: https://developer.apple.com/documentation/swiftui/animation/shouldmerge(previous:value:time:context:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# shouldMerge(previous:value:time:context:)

*Instance Method*

Returns a Boolean value that indicates whether the current animation should merge with a previous animation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
func shouldMerge<V>(previous: Animation, value: V, time: TimeInterval, context: inout AnimationContext<V>) -> Bool where V : VectorArithmetic
```
