---
title: "PositionScaleRange"
path: /documentation/charts/positionscalerange
url: https://developer.apple.com/documentation/charts/positionscalerange
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# PositionScaleRange

*Protocol*

A type that configures the x-axis and y-axis values.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PositionScaleRange : ScaleRange where Self.VisualValue == CGFloat
```

## Topics

### Type Properties

- [`plotDimension`](positionscalerange/plotdimension.md) — A scale range that fills the plot area.

### Type Methods

- [`plotDimension(padding:)`](positionscalerange/plotdimension(padding_)~13572f.md) — A scale range that fills the plot area with the given padding value at start and end.
- [`plotDimension(startPadding:endPadding:)`](positionscalerange/plotdimension(startpadding_endpadding_)~79b2e3.md) — A scale range that fills the plot area with the given padding values at start and end, respectively.

## Relationships

### Inherits From

- [`ScaleRange`](scalerange.md) — A type that you can use to configure the range of a chart.

### Conforming Types

- [`PlotDimensionScaleRange`](plotdimensionscalerange.md) — A range that represents the plot area’s width or height.

## See Also

### Scales

- [`ScaleRange`](scalerange.md) — A type that you can use to configure the range of a chart.
- [`PlotDimensionScaleRange`](plotdimensionscalerange.md) — A range that represents the plot area’s width or height.
- [`ScaleDomain`](scaledomain.md) — A type that you can use to configure the domain of a chart.
- [`AutomaticScaleDomain`](automaticscaledomain.md) — A domain that the chart infers from its data.
- [`ScaleType`](scaletype.md) — The ways you can scale the domain or range of a plot.
