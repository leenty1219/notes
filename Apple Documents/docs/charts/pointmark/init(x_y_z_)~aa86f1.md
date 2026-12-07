---
title: "init(x:y:z:)"
path: /documentation/charts/pointmark/init(x:y:z:)
url: https://developer.apple.com/documentation/charts/pointmark/init(x:y:z:)
kind: init
module: Swift Charts
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(x:y:z:)

*Initializer*

Creates a 3D point mark that plots values to x, y and z.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
nonisolated init(x: PlottableValue<some Plottable>, y: PlottableValue<some Plottable>, z: PlottableValue<some Plottable>)
```

## Parameters

- `x`: The x position.
- `y`: The y position.
- `z`: The z position.

## Discussion

> **Important**
>
> A 3D PointMark requires exactly three numeric points.

Use this initializer to plot one property with each of the x, y and z axes:

```swift
Chart3D(data) {
    PointMark(
        x: .value("Wing Length", $0.wingLength),
        y: .value("Wing Width", $0.wingWidth),
        z: .value("Weight", $0.weight)
    )
}
```

## See Also

### Creating a point mark

- [`init(x:y:)`](init(x_y_)-44ke9~27a6c9.md) — Creates a point mark that plots values to x and y.
- [`init(x:y:)`](init(x_y_)-9dswq~d2cf68.md) — Creates a point mark with fixed x position and plots values with y.
- [`init(x:y:)`](init(x_y_)-9hppd~aa1b48.md) — Creates a point mark that plots a value on x with fixed y position.
