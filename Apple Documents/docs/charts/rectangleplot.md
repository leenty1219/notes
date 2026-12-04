---
title: "RectanglePlot"
path: /documentation/charts/rectangleplot
url: https://developer.apple.com/documentation/charts/rectangleplot
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# RectanglePlot

*Structure*

Chart content that represents a collection of data using rectangles.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct RectanglePlot<Content>
```

## Overview

Use `RectanglePlot` when you want to visualize data in the same way as with [`RectangleMark`](rectanglemark.md), but you want to visualize an entire data collection with a single plot.

You can initialize and style the plot with simple values or key paths. Add modifiers with `KeyPath` before adding modifiers with simple values.

```swift
Chart {
    RectanglePlot(
        tasks,
        x: .value("Time", \.startTime, \.endTime),
        y: .value("Project", \.project)
    )
    .foregroundStyle(by: .value("Status", \.status))
    .cornerRadius(4)
}
```

## Topics

### Plotting rectangles from a collection

- [`init(_:x:y:width:height:)`](rectangleplot/init(__x_y_width_height_)~a2151d.md)
- [`init(_:x:yStart:yEnd:width:)`](rectangleplot/init(__x_ystart_yend_width_)-93op1~536e3f.md)
- [`init(_:x:yStart:yEnd:width:)`](rectangleplot/init(__x_ystart_yend_width_)-nnvk~77294c.md)
- [`init(_:x:yStart:yEnd:width:)`](rectangleplot/init(__x_ystart_yend_width_)-12u1b~5be91c.md)
- [`init(_:xStart:xEnd:y:height:)`](rectangleplot/init(__xstart_xend_y_height_)-51nra~7721bf.md)
- [`init(_:xStart:xEnd:y:height:)`](rectangleplot/init(__xstart_xend_y_height_)-8s17v~874e89.md)
- [`init(_:xStart:xEnd:y:height:)`](rectangleplot/init(__xstart_xend_y_height_)-15ish~f86421.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-46wi0~7f2182.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-4g377~f02ce8.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-6d8yb~7cedd1.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-6uuk4~f13ac4.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-741lz~c22f56.md)
- [`init(_:xStart:xEnd:yStart:yEnd:)`](rectangleplot/init(__xstart_xend_ystart_yend_)-ir9o~fcac22.md)

### Supporting types

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`VectorizedRectanglePlotContent`](vectorizedrectangleplotcontent.md) — An opaque vectorized chart content type.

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
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.
