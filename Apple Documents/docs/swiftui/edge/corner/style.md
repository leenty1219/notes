---
title: "Edge.Corner.Style"
path: /documentation/swiftui/edge/corner/style
url: https://developer.apple.com/documentation/swiftui/edge/corner/style
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# Edge.Corner.Style

*Structure*

A style that describes the corner of a rectangular shape.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct Style
```

## Overview

A corner can be square, rounded with a fixed-radius curve, or rounded with a curve that’s concentric to the container shape. For more information on how to create a shape with configurable corner styles, see [`ConcentricRectangle`](../../concentricrectangle.md).

> **See Also**
>
> [`ConcentricRectangle`](../../concentricrectangle.md), [`RoundedRectangularShape`](../../roundedrectangularshape.md)

## Topics

### Type Properties

- [`concentric`](style/concentric.md) — A rounded corner style where the corner’s radius shares a center point with the container shape’s corner radius.

### Type Methods

- [`concentric(minimum:)`](style/concentric(minimum_)~af240a.md) — A rounded corner style where the corner’s radius shares a center point with the container shape’s corner radius, with an optional minimum radius.
- [`fixed(_:)`](style/fixed(__)~4292f5.md) — A rounded corner style where the corner’s radius is the value you provide.

### Default Implementations

- [ExpressibleByFloatLiteral Implementations](style/expressiblebyfloatliteral-implementations.md)
- [ExpressibleByIntegerLiteral Implementations](style/expressiblebyintegerliteral-implementations.md)

## Relationships

### Conforms To

- [`Animatable`](../../animatable.md) — A type that describes how to animate a property of a view.
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByFloatLiteral`](../../../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../../../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
