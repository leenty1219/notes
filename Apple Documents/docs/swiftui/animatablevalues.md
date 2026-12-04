---
title: "AnimatableValues"
path: /documentation/swiftui/animatablevalues
url: https://developer.apple.com/documentation/swiftui/animatablevalues
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# AnimatableValues

*Structure*

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen struct AnimatableValues<each Value> where repeat each Value : VectorArithmetic
```

## Topics

### Initializers

- [`init(_:)`](animatablevalues/init(__)~00a2b9.md) — Creates a tuple of animatable values.

### Instance Properties

- [`magnitudeSquared`](animatablevalues/magnitudesquared.md) — The dot-product of the tuple of animatable values with itself.
- [`value`](animatablevalues/value.md) — The tuple of values.

## Relationships

### Conforms To

- [`AdditiveArithmetic`](../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.

## See Also

### Making data animatable

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`AnimatablePair`](animatablepair.md) — A pair of animatable values, which is itself animatable.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.
- [`EmptyAnimatableData`](emptyanimatabledata.md) — An empty type for animatable data.
- [`AnimatableModifier`](animatablemodifier.md) — A modifier that can create another modifier with animation. *(deprecated)*
