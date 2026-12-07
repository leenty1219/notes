---
title: "AxisContent"
path: /documentation/charts/axiscontent
url: https://developer.apple.com/documentation/charts/axiscontent
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisContent

*Protocol*

A type that represents the elements you use to build a chart’s axes.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol AxisContent
```

## Topics

### Instance Methods

- [`compositingLayer()`](axiscontent/compositinglayer().md) — Creates a compositing layer for the axis content.
- [`compositingLayer(style:)`](axiscontent/compositinglayer(style_)~396259.md) — Creates a compositing layer for the axis content, and apply view modifiers to the compositing layer.

## Relationships

### Conforming Types

- [`AnyAxisContent`](anyaxiscontent.md) — A type-erased element of a chart’s axis.
- [`AxisMarks`](axismarks.md) — A group of visual marks that a chart draws to indicate the composition of a chart’s axes.
- [`BuilderConditional`](builderconditional.md) — A conditional result from a result builder.

## See Also

### Axes

- [Customizing axes in Swift Charts](customizing-axes-in-swift-charts.md) — Improve the clarity of your chart by configuring the appearance of its axes.
- [`ChartAxisContent`](chartaxiscontent.md) — A view that represents a chart’s axis.
- [`AxisMarks`](axismarks.md) — A group of visual marks that a chart draws to indicate the composition of a chart’s axes.
- [`AnyAxisContent`](anyaxiscontent.md) — A type-erased element of a chart’s axis.
- [`AxisContentBuilder`](axiscontentbuilder.md) — A result builder that constructs axis content.
