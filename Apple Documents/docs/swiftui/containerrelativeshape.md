---
title: "ContainerRelativeShape"
path: /documentation/swiftui/containerrelativeshape
url: https://developer.apple.com/documentation/swiftui/containerrelativeshape
kind: struct
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# ContainerRelativeShape

*Structure*

A shape whose dimensions the system calculates from an inset version of the current container shape.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
@frozen struct ContainerRelativeShape
```

## Overview

If there is not a current container shape, the system provides a rectangle.

## Topics

### Creating the shape

- [`init()`](containerrelativeshape/init().md)

## Relationships

### Conforms To

- [`Animatable`](animatable.md) — A type that describes how to animate a property of a view.
- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InsettableShape`](insettableshape.md) — A shape type that is able to inset itself to produce another shape.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Setting a container shape

- [`containerShape(_:)`](view/containershape(__)~519a07.md) — Sets the container shape to use for any container relative shape or concentric rectangle within this view.
- [`InsettableShape`](insettableshape.md) — A shape type that is able to inset itself to produce another shape.
