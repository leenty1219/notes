---
title: "AnimatableModifier"
path: /documentation/swiftui/animatablemodifier
url: https://developer.apple.com/documentation/swiftui/animatablemodifier
kind: protocol
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# AnimatableModifier

*Protocol*

A modifier that can create another modifier with animation.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
protocol AnimatableModifier : Animatable, ViewModifier
```

## Relationships

### Inherits From

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`ViewModifier`](viewmodifier.md) — A modifier that you apply to a view or another view modifier, producing a different version of the original value.

## See Also

### Making data animatable

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`AnimatableValues`](animatablevalues.md)
- [`AnimatablePair`](animatablepair.md) — A pair of animatable values, which is itself animatable.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.
- [`EmptyAnimatableData`](emptyanimatabledata.md) — An empty type for animatable data.
