---
title: "AreaPlot"
path: /documentation/charts/areaplot
url: https://developer.apple.com/documentation/charts/areaplot
kind: struct
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AreaPlot

*Structure*

Chart content that represents a function or a collection of data using the area of one or more regions.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct AreaPlot<Content>
```

## Overview

Use `AreaPlot` when you want to visualize data in the same way as with [`AreaMark`](areamark.md), but you want to plot a function or visualize an entire data collection with a single plot.

### Plotting areas from a collection

You can initialize and style the plot with simple values or key paths. Add modifiers with `KeyPath` before adding modifiers with simple values.

```swift
Chart {
    AreaPlot(
        portfolioElements,
        x: .value("Date", \.date),
        y: .value("Asset value", \.assetValue),
        series: .value("Asset", \.asset),
        stacking: .standard
    )
    .foregroundStyle(by: .value("Asset", \.asset))
}
```

### Plotting functions

In addition to providing data points, you can provide a function to an `AreaPlot` to plot a function. For example, you can plot the area between y = x and y = x^2 - 1 with:

```swift
Chart {
    AreaPlot(x: "x", yStart: "x", yEnd: "x^2 - 1") { x in (yStart: x, yEnd: x * x - 1) }
}
.chartXScale(domain: -2 ... 2)
.chartYScale(domain: -4 ... 4)
```

You can also provide a single function to an `AreaPlot`. In this case it will plot the area between zero and the given function.

```swift
Chart {
    AreaPlot(x: "x", y: "x^2 - 1") { x in x * x - 1 }
}
.chartXScale(domain: -2 ... 2)
.chartYScale(domain: -4 ... 4)
```

## Topics

### Plotting areas from a collection

- [`init(_:x:y:stacking:)`](areaplot/init(__x_y_stacking_)~a813c2.md)
- [`init(_:x:y:series:stacking:)`](areaplot/init(__x_y_series_stacking_)~0c9ec4.md)
- [`init(_:xStart:xEnd:y:)`](areaplot/init(__xstart_xend_y_)~3f5ff3.md)
- [`init(_:xStart:xEnd:y:series:)`](areaplot/init(__xstart_xend_y_series_)~5a5315.md)
- [`init(_:x:yStart:yEnd:)`](areaplot/init(__x_ystart_yend_)~705f2c.md)
- [`init(_:x:yStart:yEnd:series:)`](areaplot/init(__x_ystart_yend_series_)~75bf3d.md)

### Plotting functions

- [`init(x:y:domain:function:)`](areaplot/init(x_y_domain_function_)-2fab1~d076e9.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](areaplot/init(x_y_domain_function_)-1jmpp~bb1d26.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](areaplot/init(x_y_domain_function_)-etud~bb5d22.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:y:domain:function:)`](areaplot/init(x_y_domain_function_)-39eit~a5e2bc.md) — Creates a mark that fills the area between zero and the given function.
- [`init(x:yStart:yEnd:domain:function:)`](areaplot/init(x_ystart_yend_domain_function_)-etcn~e18215.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
- [`init(x:yStart:yEnd:domain:function:)`](areaplot/init(x_ystart_yend_domain_function_)-9gui6~37d518.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
- [`init(x:yStart:yEnd:domain:function:)`](areaplot/init(x_ystart_yend_domain_function_)-5akqm~6f00df.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).
- [`init(x:yStart:yEnd:domain:function:)`](areaplot/init(x_ystart_yend_domain_function_)-23gxe~c72922.md) — Creates a mark that fills the area between two functions (yStart, yEnd) = f(x).

### Supporting types

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`VectorizedAreaPlotContent`](vectorizedareaplotcontent.md) — An opaque vectorized chart content type.
- [`FunctionAreaPlotContent`](functionareaplotcontent.md)

## Relationships

### Conforms To

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.

## See Also

### Vectorized plots

- [Creating a data visualization dashboard with Swift Charts](creating-a-data-visualization-dashboard-with-swift-charts.md) — Visualize an entire data collection efficiently by instantiating a single vectorized plot in Swift Charts.
- [`LinePlot`](lineplot.md) — Chart content that represents a function or a collection of data using a sequence of connected line segments.
- [`PointPlot`](pointplot.md) — Chart content that represents a collection of data using points.
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.
