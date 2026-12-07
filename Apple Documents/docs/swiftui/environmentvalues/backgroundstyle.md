---
title: "backgroundStyle"
path: /documentation/swiftui/environmentvalues/backgroundstyle
url: https://developer.apple.com/documentation/swiftui/environmentvalues/backgroundstyle
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# backgroundStyle

*Instance Property*

An optional style that overrides the default system background style when set.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var backgroundStyle: AnyShapeStyle? { get set }
```

## See Also

### Styling content

- [`border(_:width:)`](../view/border(__width_)~2b9d2e.md) — Adds a border to this view with the specified style and width.
- [`foregroundStyle(_:)`](../view/foregroundstyle(__)~a58dea.md) — Sets a view’s foreground elements to use a given style.
- [`foregroundStyle(_:_:)`](../view/foregroundstyle(____)~e07b0e.md) — Sets the primary and secondary levels of the foreground style in the child view.
- [`foregroundStyle(_:_:_:)`](../view/foregroundstyle(______)~310f33.md) — Sets the primary, secondary, and tertiary levels of the foreground style.
- [`backgroundStyle(_:)`](../view/backgroundstyle(__)~477471.md) — Sets the specified style to render backgrounds within the view.
- [`ShapeStyle`](../shapestyle.md) — A color or pattern to use when rendering a shape.
- [`AnyShapeStyle`](../anyshapestyle.md) — A type-erased ShapeStyle value.
- [`Gradient`](../gradient.md) — A color gradient represented as an array of color stops, each having a parametric location value.
- [`MeshGradient`](../meshgradient.md) — A two-dimensional gradient defined by a 2D grid of positioned colors.
- [`AnyGradient`](../anygradient.md) — A color gradient.
- [`ShadowStyle`](../shadowstyle.md) — A style to use when rendering shadows.
- [`Glass`](../glass.md) — A structure that defines the configuration of the Liquid Glass material.
