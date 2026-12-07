---
title: "Gradient"
path: /documentation/swiftui/gradient
url: https://developer.apple.com/documentation/swiftui/gradient
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Gradient

*Structure*

A color gradient represented as an array of color stops, each having a parametric location value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen struct Gradient
```

## Mentioned in

- [Adding a background to your view](adding-a-background-to-your-view.md)

## Topics

### Creating a gradient from colors

- [`init(colors:)`](gradient/init(colors_)~e8a5c4.md) — Creates a gradient from an array of colors.

### Creating a gradient from stops

- [`init(stops:)`](gradient/init(stops_)~3f9385.md) — Creates a gradient from an array of color stops.
- [`stops`](gradient/stops.md) — The array of color stops.
- [`Gradient.Stop`](gradient/stop.md) — One color stop in the gradient.

### Working with color spaces

- [`colorSpace(_:)`](gradient/colorspace(__)~70b69f.md) — Returns a version of the gradient that will use a specified color space for interpolating between its colors.
- [`Gradient.ColorSpace`](gradient/colorspace.md) — A method of interpolating between the colors in a gradient.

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
- [`MeshGradient`](meshgradient.md) — A two-dimensional gradient defined by a 2D grid of positioned colors.
- [`AnyGradient`](anygradient.md) — A color gradient.
- [`ShadowStyle`](shadowstyle.md) — A style to use when rendering shadows.
- [`Glass`](glass.md) — A structure that defines the configuration of the Liquid Glass material.
