---
title: "BarPlot"
path: /documentation/charts/barplot
url: https://developer.apple.com/documentation/charts/barplot
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# BarPlot

*Structure*

Chart content that represents a collection of data using bars.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct BarPlot<Content>
```

## Overview

Use `BarPlot` when you want to visualize data in the same way as with [`BarMark`](barmark.md), but you want to visualize an entire data collection with a single plot.

You can initialize and style the plot with simple values or key paths. Add modifiers with `KeyPath` before adding modifiers with simple values.

```swift
BarPlot(
    votes,
    x: .value("Party", \.party),
    y: .value("Vote count", \.voteCount)
)
.foregroundStyle(by: \.partyShapeStyle)
.cornerRadius(4)
```

## Topics

### Plotting bars from a collection

- [`init(_:x:y:width:height:stacking:)`](barplot/init(__x_y_width_height_stacking_)~c48585.md)
- [`init(_:x:yStart:yEnd:width:)`](barplot/init(__x_ystart_yend_width_)~f540f7.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](barplot/init(__x_ystart_yend_width_stacking_)-2mtih~04c688.md)
- [`init(_:x:yStart:yEnd:width:stacking:)`](barplot/init(__x_ystart_yend_width_stacking_)-680hw~72c0ef.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](barplot/init(__xstart_xend_y_height_stacking_)-16tou~be5a42.md)
- [`init(_:xStart:xEnd:y:height:stacking:)`](barplot/init(__xstart_xend_y_height_stacking_)-2x0yx~235c89.md)
- [`init(_:xStart:xEnd:y:height:)`](barplot/init(__xstart_xend_y_height_)~821e94.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](barplot/init(__xstart_xend_ystart_yend_)-48su5~e23ca3.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](barplot/init(__xstart_xend_ystart_yend_)-862wn~d15b7f.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](barplot/init(__xstart_xend_ystart_yend_)-mtdv~1640c2.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](barplot/init(__xstart_xend_ystart_yend_)-raqh~2ac7f7.md)

### Supporting types

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`VectorizedBarPlotContent`](vectorizedbarplotcontent.md) — An opaque vectorized chart content type.

## Relationships

### Conforms To

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.

## See Also

### Vectorized plots

- [Creating a data visualization dashboard with Swift Charts](creating-a-data-visualization-dashboard-with-swift-charts.md) — Visualize an entire data collection efficiently by instantiating a single vectorized plot in Swift Charts.
- [`AreaPlot`](areaplot.md) — Chart content that represents a function or a collection of data using the area of one or more regions.
- [`LinePlot`](lineplot.md) — Chart content that represents a function or a collection of data using a sequence of connected line segments.
- [`PointPlot`](pointplot.md) — Chart content that represents a collection of data using points.
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.
