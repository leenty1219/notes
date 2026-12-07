---
title: "AnyShapeStyle"
path: /documentation/swiftui/anyshapestyle
url: https://developer.apple.com/documentation/swiftui/anyshapestyle
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AnyShapeStyle

*Structure*

A type-erased ShapeStyle value.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen struct AnyShapeStyle
```

## Topics

### Creating a shape style

- [`init(_:)`](anyshapestyle/init(__)~00a2b9.md) — Create an instance from `style`.

## Relationships

### Conforms To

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
- [`Gradient`](gradient.md) — A color gradient represented as an array of color stops, each having a parametric location value.
- [`MeshGradient`](meshgradient.md) — A two-dimensional gradient defined by a 2D grid of positioned colors.
- [`AnyGradient`](anygradient.md) — A color gradient.
- [`ShadowStyle`](shadowstyle.md) — A style to use when rendering shadows.
- [`Glass`](glass.md) — A structure that defines the configuration of the Liquid Glass material.
