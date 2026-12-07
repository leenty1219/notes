---
title: "EmptyAnimatableData"
path: /documentation/swiftui/emptyanimatabledata
url: https://developer.apple.com/documentation/swiftui/emptyanimatabledata
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EmptyAnimatableData

*Structure*

An empty type for animatable data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct EmptyAnimatableData
```

## Overview

This type is suitable for use as the `animatableData` property of types that do not have any animatable properties.

## Topics

### Creating the data

- [`init()`](emptyanimatabledata/init().md)

### Manipulating the data

- [`magnitudeSquared`](emptyanimatabledata/magnitudesquared.md) — The dot-product of this animatable data instance with itself.

## Relationships

### Conforms To

- [`AdditiveArithmetic`](../swift/additivearithmetic.md) — A type with values that support addition and subtraction.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.

## See Also

### Making data animatable

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`AnimatableValues`](animatablevalues.md)
- [`AnimatablePair`](animatablepair.md) — A pair of animatable values, which is itself animatable.
- [`VectorArithmetic`](vectorarithmetic.md) — A type that can serve as the animatable data of an animatable type.
- [`AnimatableModifier`](animatablemodifier.md) — A modifier that can create another modifier with animation. *(deprecated)*
