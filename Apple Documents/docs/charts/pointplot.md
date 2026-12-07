---
title: "PointPlot"
path: /documentation/charts/pointplot
url: https://developer.apple.com/documentation/charts/pointplot
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# PointPlot

*Structure*

Chart content that represents a collection of data using points.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct PointPlot<Content>
```

## Overview

Use `PointPlot` when you want to visualize data in the same way as with [`PointMark`](pointmark.md), but you want to visualize an entire data collection with a single plot.

You can initialize and style the plot with simple values or key paths. Add modifiers with `KeyPath` before adding modifiers with simple values.

```swift
Chart {
    PointPlot(
        flightDelays,
        x: .value("Flight Distance", \.distance),
        y: .value("Flight Delay", \.delay)
    )
    .foregroundStyle(by: .value("Airline", \.airline))
    .opacity(\.opacity)
    .symbolSize(by: .value("Capacity", \.passengerCount))
    .symbol(.circle)
}
```

## Topics

### Plotting points from a collection

- [`init(_:x:y:)`](pointplot/init(__x_y_)-1a9af~4d50d8.md)
- [`init(_:x:y:)`](pointplot/init(__x_y_)-1p6px~e17bc6.md)
- [`init(_:x:y:)`](pointplot/init(__x_y_)-72pm2~221194.md)
- [`init(_:x:y:)`](pointplot/init(__x_y_)-7frpp~0981d7.md)
- [`init(_:x:y:)`](pointplot/init(__x_y_)-9p3yg~e42c30.md)

### Supporting types

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`VectorizedPointPlotContent`](vectorizedpointplotcontent.md) — An opaque vectorized chart content type.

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
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.
