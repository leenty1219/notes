---
title: "AnyGradient"
path: /documentation/swiftui/anygradient
url: https://developer.apple.com/documentation/swiftui/anygradient
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AnyGradient

*Structure*

A color gradient.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct AnyGradient
```

## Overview

When used as a [`ShapeStyle`](shapestyle.md), this type draws a linear gradient with start-point [0.5, 0] and end-point [0.5, 1].

## Topics

### Creating a gradient

- [`init(_:)`](anygradient/init(__)~00a2b9.md) — Creates a new instance from the specified gradient.

### Working with color spaces

- [`colorSpace(_:)`](anygradient/colorspace(__)~70b69f.md) — Returns a version of the gradient that will use a specified color space for interpolating between its colors.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ScaleRange`](../charts/scalerange.md) — A type that you can use to configure the range of a chart.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ShapeStyle`](shapestyle.md) — A color or pattern to use when rendering a shape.

## See Also

### Styling content

- [`border(_:width:)`](view/border(__width_)~2b9d2e.md) — Adds a border to this view with the specified style and width.
- [`foregroundStyle(_:)`](view/foregroundstyle(__)~a58dea.md) — Sets a view’s foreground elements to use a given style.
- [`foregroundStyle(_:_:)`](view/foregroundstyle(____)~e07b0e.md) — Sets the primary and secondary levels of the foreground style in the child view.
- [`foregroundStyle(_:_:_:)`](view/foregroundstyle(______)~310f33.md) — Sets the primary, secondary, and tertiary levels of the foreground style.
- [`backgroundStyle(_:)`](view/backgroundstyle(__)~477471.md) — Sets the specified style to render backgrounds within the view.
- [`backgroundStyle`](environmentvalues/backgroundstyle.md) — An optional style that overrides the default system background style when set.
- [`ShapeStyle`](shapestyle.md) — A color or pattern to use when rendering a shape.
- [`AnyShapeStyle`](anyshapestyle.md) — A type-erased ShapeStyle value.
- [`Gradient`](gradient.md) — A color gradient represented as an array of color stops, each having a parametric location value.
- [`MeshGradient`](meshgradient.md) — A two-dimensional gradient defined by a 2D grid of positioned colors.
- [`ShadowStyle`](shadowstyle.md) — A style to use when rendering shadows.
- [`Glass`](glass.md) — A structure that defines the configuration of the Liquid Glass material.
