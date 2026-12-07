---
title: "Capsule"
path: /documentation/swiftui/capsule
url: https://developer.apple.com/documentation/swiftui/capsule
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Capsule

*Structure*

A capsule shape aligned inside the frame of the view containing it.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Capsule
```

## Mentioned in

- [Applying Liquid Glass to custom views](applying-liquid-glass-to-custom-views.md)

## Overview

A capsule shape is equivalent to a rounded rectangle where the corner radius is chosen as half the length of the rectangle’s smallest edge.

## Topics

### Creating a capsule

- [`init(style:)`](capsule/init(style_)~81abce.md) — Creates a new capsule shape.

### Getting the shape’s characteristics

- [`style`](capsule/style.md)

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InsettableShape`](insettableshape.md) — A shape type that is able to inset itself to produce another shape.
- [`RoundedRectangularShape`](roundedrectangularshape.md) — A protocol of [`InsettableShape`](insettableshape.md) that describes a rounded rectangular shape.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Creating circular shapes

- [`Circle`](circle.md) — A circle centered on the frame of the view containing it.
- [`Ellipse`](ellipse.md) — An ellipse aligned inside the frame of the view containing it.
