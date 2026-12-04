---
title: "SurfacePlot"
path: /documentation/charts/surfaceplot
url: https://developer.apple.com/documentation/charts/surfaceplot
kind: struct
module: Swift Charts
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# SurfacePlot

*Structure*

Chart content that represents a mathematical function of two variables using a 3D surface.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
@MainActor @preconcurrency struct SurfacePlot
```

## Overview

Use `SurfacePlot` to visualize a 3D surface for functions of the form `y = f(x, z)`

## Overview

To create a `SurfacePlot`, provide a closure that takes `x` and `z` values as input and returns a `y` value. For example, to draw the function `y = sin(2 * x) * cos(2 * z)`, you write:

```swift
Chart3D {
    SurfacePlot(x: "x", y: "y", z: "z") { x, z in
        sin(2 * x) * cos(2 * z)
    }
    .foregroundStyle(.heightBased)
}
.chartXScale(domain: -2...2)
.chartYScale(domain: -1...1)
.chartZScale(domain: -2...2)
```

You can also explicitly define the plotting space of your `Chart3D` using the `Chart/chartXScale(domain:range:type:)->View`, `Chart/chartYScale(domain:range:type:)->View`, and `Chart/chartYScale(domain:range:type:)->View` modifiers.

## Styling the Surface

You can style the surface using standard Swift Charts modifiers like `foregroundStyle(_:)-(Chart3DSurfaceStyle)->Chart3DContent`. You may find this useful for Charts that contain more than one `SurfacePlot`. A common and effective style for surfaces is [`heightBased`](chart3dsurfacestyle/heightbased.md), which creates a gradient using colors based on the y-value of your surface, making it easier to perceive its shape. You can also use [`normalBased`](chart3dsurfacestyle/normalbased.md) to color points on the `SurfacePlot` based on the direction that it is facing.

```swift
Chart3D {
    SurfacePlot(x: "x", y: "y", z: "z") { x, z in
        sin(2 * x) * cos(2 * z) * 0.5
    }
    .foregroundStyle(.heightBased)

    SurfacePlot(x: "x", y: "y", z: "z") { x, z in
        sin(4 * x) * cos(4 * z) * 0.2 - 1
    }
    .foregroundStyle(.normalBased)
}
.chartXScale(domain: -2...2)
.chartYScale(domain: -1.5...1)
.chartZScale(domain: -2...2)
```

Chart content that represents a collection of data using three-dimensional data.

## Topics

### Initializers

- [`init(x:y:z:function:)`](surfaceplot/init(x_y_z_function_)-2dqgp~7e128c.md) — Creates a SurfacePlot that represents a function y = f(x, z).
- [`init(x:y:z:function:)`](surfaceplot/init(x_y_z_function_)-6c5e6~19c2f9.md) — Creates a SurfacePlot that represents a function y = f(x, z).
- [`init(x:y:z:function:)`](surfaceplot/init(x_y_z_function_)-8mf5t~4fb20e.md) — Creates a SurfacePlot that represents a function y = f(x, z).
- [`init(x:y:z:function:)`](surfaceplot/init(x_y_z_function_)-9xdw2~443e2c.md) — Creates a SurfacePlot that represents a function y = f(x, z).

## Relationships

### Conforms To

- [`Chart3DContent`](chart3dcontent.md) — A type that represents the three-dimensional content that you draw on a chart.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### 3D charts

- [`Chart3D`](chart3d.md) — A SwiftUI view that displays interactive 3D charts and visualizations.
- [`Chart3DContent`](chart3dcontent.md) — A type that represents the three-dimensional content that you draw on a chart.
- [`Chart3DContentBuilder`](chart3dcontentbuilder.md) — A result builder that you use to compose the three-dimensional contents of a chart.
