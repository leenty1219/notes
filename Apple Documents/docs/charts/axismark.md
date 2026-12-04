---
title: "AxisMark"
path: /documentation/charts/axismark
url: https://developer.apple.com/documentation/charts/axismark
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisMark

*Protocol*

A type that serves as the basic building block for the elements of an axis.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol AxisMark
```

## Mentioned in

- [Customizing axes in Swift Charts](customizing-axes-in-swift-charts.md)

## Topics

### Instance Methods

- [`font(_:)`](axismark/font(__)~d141ae.md) — Sets the default font for text in this axis content.
- [`foregroundStyle(_:)`](axismark/foregroundstyle(__)~a58dea.md) — Sets the axis content’s foreground elements to use a given style.
- [`offset(_:)`](axismark/offset(__)~3daa2b.md)
- [`offset(x:y:)`](axismark/offset(x_y_)~ac9c78.md)

## Relationships

### Conforming Types

- [`AnyAxisMark`](anyaxismark.md) — A type-erased axis mark.
- [`AxisGridLine`](axisgridline.md) — A line that a chart draws across its plot area to indicate a reference point along a particular axis.
- [`AxisTick`](axistick.md) — A mark that a chart draws on an axis to indicate a reference point along that axis.
- [`AxisValueLabel`](axisvaluelabel.md) — A label that describes the value for an axis mark.
- [`BuilderConditional`](builderconditional.md) — A conditional result from a result builder.

## See Also

### Axis marks

- [`AxisTick`](axistick.md) — A mark that a chart draws on an axis to indicate a reference point along that axis.
- [`AxisGridLine`](axisgridline.md) — A line that a chart draws across its plot area to indicate a reference point along a particular axis.
- [`AxisValueLabel`](axisvaluelabel.md) — A label that describes the value for an axis mark.
- [`AxisValue`](axisvalue.md) — A value for an axis mark.
- [`AnyAxisMark`](anyaxismark.md) — A type-erased axis mark.
- [`AxisMarkBuilder`](axismarkbuilder.md) — A result builder that constructs axis marks and overrides default marks.
