---
title: "Chart3DContent"
path: /documentation/charts/chart3dcontent
url: https://developer.apple.com/documentation/charts/chart3dcontent
kind: protocol
module: Swift Charts
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# Chart3DContent

*Protocol*

A type that represents the three-dimensional content that you draw on a chart.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
@MainActor @preconcurrency protocol Chart3DContent
```

## Topics

### Associated Types

- [`Body`](chart3dcontent/body-swift.associatedtype.md)

### Instance Properties

- [`body`](chart3dcontent/body-swift.property.md)

### Instance Methods

- [`foregroundStyle(_:)`](chart3dcontent/foregroundstyle(__)-1pjaq~bdac75.md)
- [`foregroundStyle(_:)`](chart3dcontent/foregroundstyle(__)-7skde~f43c31.md)
- [`foregroundStyle(by:)`](chart3dcontent/foregroundstyle(by_)~dc16c1.md)
- [`metalness(_:)`](chart3dcontent/metalness(__)~bb2dcd.md) — A value that controls whether the surface has a metallic look.
- [`roughness(_:)`](chart3dcontent/roughness(__)~794780.md) — A value that controls the degree of surface roughness.
- [`symbol(_:)`](chart3dcontent/symbol(__)~7e7452.md)
- [`symbolRotation(_:)`](chart3dcontent/symbolrotation(__)~3ce1cd.md) — Set the rotation of a 3D symbol.
- [`symbolSize(_:)`](chart3dcontent/symbolsize(__)~7c694b.md)

## Relationships

### Conforming Types

- [`BuilderConditional`](builderconditional.md) — A conditional result from a result builder.
- [`PointMark`](pointmark.md) — Chart content that represents data using points.
- [`RectangleMark`](rectanglemark.md) — Chart content that represents data using rectangles.
- [`RuleMark`](rulemark.md) — Chart content that represents data using a single horizontal or vertical rule.
- [`SurfacePlot`](surfaceplot.md) — Chart content that represents a mathematical function of two variables using a 3D surface.

## See Also

### 3D charts

- [`Chart3D`](chart3d.md) — A SwiftUI view that displays interactive 3D charts and visualizations.
- [`Chart3DContentBuilder`](chart3dcontentbuilder.md) — A result builder that you use to compose the three-dimensional contents of a chart.
- [`SurfacePlot`](surfaceplot.md) — Chart content that represents a mathematical function of two variables using a 3D surface.
