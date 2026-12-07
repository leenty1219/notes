---
title: "AxisMarks"
path: /documentation/charts/axismarks
url: https://developer.apple.com/documentation/charts/axismarks
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisMarks

*Structure*

A group of visual marks that a chart draws to indicate the composition of a chart’s axes.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AxisMarks<Content> where Content : AxisMark
```

## Mentioned in

- [Customizing axes in Swift Charts](customizing-axes-in-swift-charts.md)

## Topics

### Supporting types

- [`AxisMarkPreset`](axismarkpreset.md) — Describes preset styles for axis markers.
- [`AxisMarkValues`](axismarkvalues.md) — Describes the values the axis markers will present (one for each value).
- [`AxisMarkPosition`](axismarkposition.md) — Describes the position of axis markers.

### Initializers

- [`init(format:preset:position:values:stroke:)`](axismarks/init(format_preset_position_values_stroke_)-8fe1o~787323.md) — Creates axis markers with the given properties, will override default markers. Default content will be used for the axis markers.
- [`init(format:preset:position:values:stroke:)`](axismarks/init(format_preset_position_values_stroke_)-98cpl~1410b3.md) — Creates axis markers with the given properties, will override default markers. Default content will be used for the axis markers.
- [`init(preset:position:values:content:)`](axismarks/init(preset_position_values_content_)-1n9x7~f1a1c5.md) — Creates axis markers with the given properties, will override default markers.
- [`init(preset:position:values:content:)`](axismarks/init(preset_position_values_content_)-4a4x7~4680ac.md) — Creates axis markers with the given properties, will override default markers.
- [`init(preset:position:values:content:)`](axismarks/init(preset_position_values_content_)-6b1jq~44e6f0.md) — Creates axis markers with the given properties,will override default markers.
- [`init(preset:position:values:content:)`](axismarks/init(preset_position_values_content_)-7414i~db4f6f.md) — Creates axis markers with the given properties,will override default markers.
- [`init(preset:position:values:stroke:)`](axismarks/init(preset_position_values_stroke_)-8uk65~340ab2.md) — Creates axis markers with the given properties, will override default markers. Default content will be used for the axis markers.
- [`init(preset:position:values:stroke:)`](axismarks/init(preset_position_values_stroke_)-8xkl5~4bfd58.md) — Creates axis markers with the given properties, will override default markers. Default content will be used for the axis markers.

## Relationships

### Conforms To

- [`AxisContent`](axiscontent.md) — A type that represents the elements you use to build a chart’s axes.

## See Also

### Axes

- [Customizing axes in Swift Charts](customizing-axes-in-swift-charts.md) — Improve the clarity of your chart by configuring the appearance of its axes.
- [`ChartAxisContent`](chartaxiscontent.md) — A view that represents a chart’s axis.
- [`AxisContent`](axiscontent.md) — A type that represents the elements you use to build a chart’s axes.
- [`AnyAxisContent`](anyaxiscontent.md) — A type-erased element of a chart’s axis.
- [`AxisContentBuilder`](axiscontentbuilder.md) — A result builder that constructs axis content.
