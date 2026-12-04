---
title: "AnimatablePair"
path: /documentation/swiftui/animatablepair
url: https://developer.apple.com/documentation/swiftui/animatablepair
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnimatablePair

*Structure*

A pair of animatable values, which is itself animatable.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct AnimatablePair<First, Second> where First : VectorArithmetic, Second : VectorArithmetic
```

## Topics

### Creating an animatable pair

- [`init(_:_:)`](animatablepair/init(____)~2e71c0.md) — Creates an animated pair with the provided values.

### Getting the constituent animations

- [`first`](animatablepair/first.md) — The first value.
- [`second`](animatablepair/second.md) — The second value.

### Manipulating values

- [`magnitudeSquared`](animatablepair/magnitudesquared.md) — The dot-product of this animated pair with itself.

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
- [`AnimatableValues`](animatablevalues.md)
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.
- [`EmptyAnimatableData`](emptyanimatabledata.md) — An empty type for animatable data.
- [`AnimatableModifier`](animatablemodifier.md) — A modifier that can create another modifier with animation. *(deprecated)*
