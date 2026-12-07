---
title: "VectorizedChartContent"
path: /documentation/charts/vectorizedchartcontent
url: https://developer.apple.com/documentation/charts/vectorizedchartcontent
kind: protocol
module: Swift Charts
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# VectorizedChartContent

*Protocol*

A generic type that represents content conveyed via a chart.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
protocol VectorizedChartContent<DataElement> : ChartContent
```

## Overview

Its primary associated type represents the data element, sometimes called *data point*, *observation* or *aggregate*.

Usually, `DataElement` has properties to determine visual attributes directly, or indirectly by encoding `Plottable` values through a chart scale.

## Topics

### Styling marks

- [`foregroundStyle(_:)`](vectorizedchartcontent/foregroundstyle(__)~a58dea.md) — Represents data using a foreground style.
- [`opacity(_:)`](vectorizedchartcontent/opacity(__)~09a993.md)
- [`lineStyle(_:)`](vectorizedchartcontent/linestyle(__)~c0b54b.md) — Represents data using line styles.
- [`position(by:axis:span:)`](vectorizedchartcontent/position(by_axis_span_)~0385c5.md)

### Setting symbol appearance

- [`symbol(by:)`](vectorizedchartcontent/symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(_:)`](vectorizedchartcontent/symbolsize(__)-12tl1~d95b89.md) — Sets the plotting symbol size for the chart content.
- [`symbolSize(_:)`](vectorizedchartcontent/symbolsize(__)-3nwop~f13fa9.md) — Sets the plotting symbol size for the chart content according to a perceived area.

### Encoding data into mark characteristics

- [`foregroundStyle(by:)`](vectorizedchartcontent/foregroundstyle(by_)~dc16c1.md) — Represents data using a foreground style.
- [`lineStyle(by:)`](vectorizedchartcontent/linestyle(by_)~99b91b.md) — Represents data using line styles.
- [`symbol(by:)`](vectorizedchartcontent/symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(by:)`](vectorizedchartcontent/symbolsize(by_)~c04041.md) — Represents data using symbol sizes.

### Configuring accessibility

- [`accessibilityHidden(_:)`](vectorizedchartcontent/accessibilityhidden(__)~1eb824.md) — Specifies whether to hide this chart content from system accessibility features.
- [`accessibilityIdentifier(_:)`](vectorizedchartcontent/accessibilityidentifier(__)~8d7696.md) — Adds an identifier string to the chart content.
- [`accessibilityLabel(_:)`](vectorizedchartcontent/accessibilitylabel(__)-5r0pw~ab4ba4.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](vectorizedchartcontent/accessibilitylabel(__)-8zoay~29979d.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](vectorizedchartcontent/accessibilitylabel(__)-46jbt~98dc89.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityValue(_:)`](vectorizedchartcontent/accessibilityvalue(__)-2rv8b~aafaad.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](vectorizedchartcontent/accessibilityvalue(__)-pylk~e4a5e7.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](vectorizedchartcontent/accessibilityvalue(__)-3dei8~6a4589.md) — Adds a description of the value that the chart content contains.

### Supporting types

- [`PlottableProjection`](plottableprojection.md)

### Associated Types

- [`DataElement`](vectorizedchartcontent/dataelement.md)

## Relationships

### Inherits From

- [`ChartContent`](chartcontent.md) — A type that represents the content that you draw on a chart.

### Conforming Types

- [`AreaPlot`](areaplot.md) — Chart content that represents a function or a collection of data using the area of one or more regions.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`LinePlot`](lineplot.md) — Chart content that represents a function or a collection of data using a sequence of connected line segments.
- [`PointPlot`](pointplot.md) — Chart content that represents a collection of data using points.
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedAreaPlotContent`](vectorizedareaplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedBarPlotContent`](vectorizedbarplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedLinePlotContent`](vectorizedlineplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedPointPlotContent`](vectorizedpointplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedRectanglePlotContent`](vectorizedrectangleplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedRulePlotContent`](vectorizedruleplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedSectorPlotContent`](vectorizedsectorplotcontent.md) — An opaque vectorized chart content type.

## See Also

### Vectorized plots

- [Creating a data visualization dashboard with Swift Charts](creating-a-data-visualization-dashboard-with-swift-charts.md) — Visualize an entire data collection efficiently by instantiating a single vectorized plot in Swift Charts.
- [`AreaPlot`](areaplot.md) — Chart content that represents a function or a collection of data using the area of one or more regions.
- [`LinePlot`](lineplot.md) — Chart content that represents a function or a collection of data using a sequence of connected line segments.
- [`PointPlot`](pointplot.md) — Chart content that represents a collection of data using points.
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
