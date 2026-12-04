---
title: "AxisTick"
path: /documentation/charts/axistick
url: https://developer.apple.com/documentation/charts/axistick
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisTick

*Structure*

A mark that a chart draws on an axis to indicate a reference point along that axis.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AxisTick
```

## Mentioned in

- [Customizing axes in Swift Charts](customizing-axes-in-swift-charts.md)

## Topics

### Structures

- [`AxisTick.Length`](axistick/length.md) — Describes the length of a tick.

### Initializers

- [`init(centered:length:stroke:)`](axistick/init(centered_length_stroke_)-7azpy~eadf44.md) — Creates an axis tick with the given properties.
- [`init(centered:length:stroke:)`](axistick/init(centered_length_stroke_)-93rvh~2bbf30.md) — Creates an axis tick with the given properties.

## Relationships

### Conforms To

- [`AxisMark`](axismark.md) — A type that serves as the basic building block for the elements of an axis.

## See Also

### Axis marks

- [`AxisMark`](axismark.md) — A type that serves as the basic building block for the elements of an axis.
- [`AxisGridLine`](axisgridline.md) — A line that a chart draws across its plot area to indicate a reference point along a particular axis.
- [`AxisValueLabel`](axisvaluelabel.md) — A label that describes the value for an axis mark.
- [`AxisValue`](axisvalue.md) — A value for an axis mark.
- [`AnyAxisMark`](anyaxismark.md) — A type-erased axis mark.
- [`AxisMarkBuilder`](axismarkbuilder.md) — A result builder that constructs axis marks and overrides default marks.
