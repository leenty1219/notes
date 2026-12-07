---
title: "init(x:y:z:function:)"
path: /documentation/charts/surfaceplot/init(x:y:z:function:)-8mf5t
url: https://developer.apple.com/documentation/charts/surfaceplot/init(x:y:z:function:)-8mf5t
kind: init
module: Swift Charts
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(x:y:z:function:)

*Initializer*

Creates a SurfacePlot that represents a function y = f(x, z).

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
nonisolated init(x: LocalizedStringResource, y: LocalizedStringResource, z: LocalizedStringResource, function: @escaping @Sendable (Double, Double) -> Double)
```

## Parameters

- `x`: The x label.
- `y`: The y label.
- `z`: The z label.
- `function`: The function to graph.

## Discussion

> **Note**
>
> For x and z value pairs where the function is undefined or is infinity, the function is expected to return `Double.nan`
