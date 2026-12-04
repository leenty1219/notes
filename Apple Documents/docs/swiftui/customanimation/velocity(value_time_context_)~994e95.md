---
title: "velocity(value:time:context:)"
path: /documentation/swiftui/customanimation/velocity(value:time:context:)
url: https://developer.apple.com/documentation/swiftui/customanimation/velocity(value:time:context:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# velocity(value:time:context:)

*Instance Method*

Calculates the velocity of the animation at a specified time.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
nonisolated func velocity<V>(value: V, time: TimeInterval, context: AnimationContext<V>) -> V? where V : VectorArithmetic
```

## Parameters

- `value`: The vector to animate towards.
- `time`: The amount of time since the start of the animation.
- `context`: An instance of [`AnimationContext`](../animationcontext.md) that provides access to state and the animation environment.

## Return Value

The current velocity of the animation, or `nil` if the animation has finished.

## Discussion

Implement this method to provide the velocity of the animation at a given time. Should subsequent animations merge with the animation, the system preserves continuity of the velocity between animations.

The default implementation of this method returns `nil`.

> **Note**
>
> State and environment data is available to this method via the `context` parameter, but `context` is read-only. This behavior is different than with [`animate(value:time:context:)`](animate(value_time_context_)~f6fa7f.md) and [`shouldMerge(previous:value:time:context:)`](shouldmerge(previous_value_time_context_)~970a9e.md) where `context` is an `inout` parameter, letting you change the context including state data of the animation. For more information about managing state data in a custom animation, see [`AnimationContext`](../animationcontext.md).

## Default Implementations

### CustomAnimation Implementations

- [`velocity(value:time:context:)`](velocity(value_time_context_)-78qjv~61da49.md) — Calculates the velocity of the animation at a specified time.
