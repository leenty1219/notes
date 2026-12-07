---
title: "ChartContent"
path: /documentation/charts/chartcontent
url: https://developer.apple.com/documentation/charts/chartcontent
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ChartContent

*Protocol*

A type that represents the content that you draw on a chart.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@MainActor @preconcurrency protocol ChartContent
```

## Overview

You build a [`Chart`](chart.md) by adding instances that conform to the `ChartContent` protocol to the chart’s `content` closure. The following example adds three explicit [`BarMark`](barmark.md) instances to a chart:

```swift
Chart {
    BarMark(
        x: .value("Shape Type", "Cube"),
        y: .value("Total Count", 5)
    )
    BarMark(
        x: .value("Shape Type", "Sphere"),
        y: .value("Total Count", 6)
    )
    BarMark(
        x: .value("Shape Type", "Pyramid"),
        y: .value("Total Count", 4)
    )
}
```

The chart draws marks that correspond to the instances that you specify:

![A bar chart with three vertical bars, all in the same color. The first is labeled Cube and has a value of 5. The second is labeled Sphere and has a value of 6. The third is labeled Pyramid and has a value of 4.](https://developer.apple.com/images/com.apple.Charts/ChartContent-1-macOS@2x.png)

You can combine any number of marks or types of marks in a single chart by listing them individually as shown in the above example, wrapping them in a [`ForEach`](../swiftui/foreach.md), or any combination of these. For some mark types, like [`LineMark`](linemark.md), you can group the marks into series using the mark’s `series` initialization parameter.

### Configure chart content

The `ChartContent` protocol provides a set of modifiers that you use to configure the properties of chart content. These behave like SwiftUI view modifiers, except that they act on chart content rather than views. Any of the types that conform to the protocol can use these modifiers. For example, you can add the [`foregroundStyle(_:)`](chartcontent/foregroundstyle(__)~a58dea.md) modifier to the bar representing the number of spheres in the previous example to make it red:

```swift
BarMark(
    x: .value("Shape Type", "Sphere"),
    y: .value("Total Count", 6)
)
.foregroundStyle(.red)
```

![A bar chart with three vertical bars. The first and third bars are blue while the middle bar is red. The first is labeled Cube and has a value of 5. The second is labeled Sphere and has a value of 6. The third is labeled Pyramid and has a value of 4.](https://developer.apple.com/images/com.apple.Charts/ChartContent-2-macOS@2x.png)

## Topics

### Styling marks

- [`foregroundStyle(_:)`](chartcontent/foregroundstyle(__)~a58dea.md) — Sets the foreground style for the chart content.
- [`opacity(_:)`](chartcontent/opacity(__)~09a993.md) — Sets the opacity for the chart content.
- [`blur(radius:)`](chartcontent/blur(radius_)~68c9d4.md) — Applies a Gaussian blur to this chart content.
- [`cornerRadius(_:style:)`](chartcontent/cornerradius(__style_)~6f2aa5.md) — Sets the corner radius of the chart content.
- [`lineStyle(_:)`](chartcontent/linestyle(__)~c0b54b.md) — Sets the style for line marks.
- [`shadow(color:radius:x:y:)`](chartcontent/shadow(color_radius_x_y_)~36b3d9.md) — A chart content that adds a shadow to this chart content.
- [`interpolationMethod(_:)`](chartcontent/interpolationmethod(__)~90facb.md) — Plots line and area marks with the interpolation method that you specify.

### Positioning marks

- [`offset(_:)`](chartcontent/offset(__)~3daa2b.md) — Applies an offset that you specify as a size to the chart content.
- [`offset(x:y:)`](chartcontent/offset(x_y_)~ac9c78.md) — Applies a vertical and horizontal offset to the chart content.
- [`offset(x:yStart:yEnd:)`](chartcontent/offset(x_ystart_yend_)~79a8ce.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:y:)`](chartcontent/offset(xstart_xend_y_)~c6114b.md) — Applies an offset to the chart content.
- [`offset(xStart:xEnd:yStart:yEnd:)`](chartcontent/offset(xstart_xend_ystart_yend_)~11a906.md) — Applies an offset to the chart content.
- [`alignsMarkStylesWithPlotArea(_:)`](chartcontent/alignsmarkstyleswithplotarea(__)~fc4535.md) — Aligns this item’s styles with the chart’s plot area.

### Setting symbol appearance

- [`symbol(_:)`](chartcontent/symbol(__)~7e7452.md) — Sets a plotting symbol type for the chart content.
- [`symbol(symbol:)`](chartcontent/symbol(symbol_)~e65c5e.md) — Sets a SwiftUI view to use as the symbol for the chart content.
- [`symbolSize(_:)`](chartcontent/symbolsize(__)-7s0vk~52dce3.md) — Sets the plotting symbol size for the chart content.
- [`symbolSize(_:)`](chartcontent/symbolsize(__)-8dtyt~f08830.md) — Sets the plotting symbol size for the chart content according to a perceived area.

### Encoding data into mark characteristics

- [`foregroundStyle(by:)`](chartcontent/foregroundstyle(by_)~dc16c1.md) — Represents data using a foreground style.
- [`lineStyle(by:)`](chartcontent/linestyle(by_)~99b91b.md) — Represents data using line styles.
- [`position(by:axis:span:)`](chartcontent/position(by_axis_span_)~0385c5.md) — Represents data using position.
- [`symbol(by:)`](chartcontent/symbol(by_)~ca43c4.md) — Represents data using different kinds of symbols.
- [`symbolSize(by:)`](chartcontent/symbolsize(by_)~c04041.md) — Represents data using symbol sizes.

### Annotating marks

- [`annotation(position:alignment:spacing:content:)`](chartcontent/annotation(position_alignment_spacing_content_)-65emh~f2ad4a.md) — Annotates this mark or collection of marks with a view positioned relative to its bounds.
- [`annotation(position:alignment:spacing:content:)`](chartcontent/annotation(position_alignment_spacing_content_)-26b2f~5b2427.md) — Annotates this mark or collection of marks with a view positioned relative to its bounds.
- [`annotation(position:alignment:spacing:overflowResolution:content:)`](chartcontent/annotation(position_alignment_spacing_overflowresolution_content_)-1kiow~9f94ff.md) — Annotates this mark or collection of marks with a view positioned relative to its bounds.
- [`annotation(position:alignment:spacing:overflowResolution:content:)`](chartcontent/annotation(position_alignment_spacing_overflowresolution_content_)-6w4p3~4e2aa7.md) — Annotates this mark or collection of marks with a view positioned relative to its bounds.

### Layering chart content

- [`compositingLayer()`](chartcontent/compositinglayer().md)
- [`compositingLayer(style:)`](chartcontent/compositinglayer(style_)~396259.md)
- [`zIndex(_:)`](chartcontent/zindex(__)~c7ae4d.md) — Controls the display order of overlapping chart content.

### Masking and clipping

- [`mask(content:)`](chartcontent/mask(content_)~20aaee.md) — Masks chart content using the alpha channel of the specified content.
- [`clipShape(_:style:)`](chartcontent/clipshape(__style_)~2e1fa6.md) — Sets a clip shape for the chart content.

### Configuring accessibility

- [`accessibilityHidden(_:)`](chartcontent/accessibilityhidden(__)~1eb824.md) — Specifies whether to hide this chart content from system accessibility features.
- [`accessibilityIdentifier(_:)`](chartcontent/accessibilityidentifier(__)~8d7696.md) — Adds an identifier string to the chart content.
- [`accessibilityLabel(_:)`](chartcontent/accessibilitylabel(__)-40zjp~3a3b02.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](chartcontent/accessibilitylabel(__)-5gk8d~26c902.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](chartcontent/accessibilitylabel(__)-28985~7ac0dc.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityLabel(_:)`](chartcontent/accessibilitylabel(__)-9tbjv~b1b0bd.md) — Adds a label to the chart content that describes its contents.
- [`accessibilityValue(_:)`](chartcontent/accessibilityvalue(__)-33c0e~0d088c.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](chartcontent/accessibilityvalue(__)-4k545~0f4454.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](chartcontent/accessibilityvalue(__)-5g7o4~ae69fd.md) — Adds a description of the value that the chart content contains.
- [`accessibilityValue(_:)`](chartcontent/accessibilityvalue(__)-4f8vo~50b7cf.md) — Adds a description of the value that the chart content contains.

### Implementing chart content

- [`body`](chartcontent/body-swift.property.md) — The content and behavior of the chart content.
- [`Body`](chartcontent/body-swift.associatedtype.md) — The type of chart content contained in the body of this instance.

### Supporting types

- [`AnyChartContent`](anychartcontent.md) — A type-erased chart content.

## Relationships

### Inherited By

- [`VectorizedChartContent`](vectorizedchartcontent.md) — A generic type that represents content conveyed via a chart.

### Conforming Types

- [`AnyChartContent`](anychartcontent.md) — A type-erased chart content.
- [`AreaMark`](areamark.md) — Chart content that represents data using the area of one or more regions.
- [`AreaPlot`](areaplot.md) — Chart content that represents a function or a collection of data using the area of one or more regions.
- [`BarMark`](barmark.md) — Chart content that represents data using bars.
- [`BarPlot`](barplot.md) — Chart content that represents a collection of data using bars.
- [`BuilderConditional`](builderconditional.md) — A conditional result from a result builder.
- [`FunctionAreaPlotContent`](functionareaplotcontent.md)
- [`FunctionLinePlotContent`](functionlineplotcontent.md)
- [`LineMark`](linemark.md) — Chart content that represents data using a sequence of connected line segments.
- [`LinePlot`](lineplot.md) — Chart content that represents a function or a collection of data using a sequence of connected line segments.
- [`Plot`](plot.md) — A mechanism for grouping chart contents into a single entity.
- [`PointMark`](pointmark.md) — Chart content that represents data using points.
- [`PointPlot`](pointplot.md) — Chart content that represents a collection of data using points.
- [`RectangleMark`](rectanglemark.md) — Chart content that represents data using rectangles.
- [`RectanglePlot`](rectangleplot.md) — Chart content that represents a collection of data using rectangles.
- [`RuleMark`](rulemark.md) — Chart content that represents data using a single horizontal or vertical rule.
- [`RulePlot`](ruleplot.md) — Chart content that represents a collection of data using a single horizontal or vertical rule.
- [`SectorMark`](sectormark.md) — A sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`SectorPlot`](sectorplot.md) — Chart content that represents a collection of data using a sector of a pie or donut chart, which shows how individual categories make up a meaningful total.
- [`VectorizedAreaPlotContent`](vectorizedareaplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedBarPlotContent`](vectorizedbarplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedLinePlotContent`](vectorizedlineplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedPointPlotContent`](vectorizedpointplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedRectanglePlotContent`](vectorizedrectangleplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedRulePlotContent`](vectorizedruleplotcontent.md) — An opaque vectorized chart content type.
- [`VectorizedSectorPlotContent`](vectorizedsectorplotcontent.md) — An opaque vectorized chart content type.

## See Also

### Charts

- [Creating a chart using Swift Charts](creating-a-chart-using-swift-charts.md) — Make a chart by combining chart building blocks in SwiftUI.
- [Visualizing your app’s data](visualizing-your-app-s-data.md) — Build complex and interactive charts using Swift Charts.
- [`Chart`](chart.md) — A SwiftUI view that displays a chart.
- [`ChartContentBuilder`](chartcontentbuilder.md) — A result builder that you use to compose the contents of a chart.
- [`Plot`](plot.md) — A mechanism for grouping chart contents into a single entity.
