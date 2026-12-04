---
title: "ChartSymbolShape"
path: /documentation/charts/chartsymbolshape
url: https://developer.apple.com/documentation/charts/chartsymbolshape
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# ChartSymbolShape

*Protocol*

A type that can act as a shape for the marks that you add to a chart.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol ChartSymbolShape : Shape
```

## Topics

### Instance Properties

- [`perceptualUnitRect`](chartsymbolshape/perceptualunitrect.md) — Returns a rectangle that bounds the shape in such a way that viewers perceive it as having the same size and position as a unit rectangle.

### Instance Methods

- [`strokeBorder(lineWidth:)`](chartsymbolshape/strokeborder(linewidth_)~654822.md)
- [`strokeBorder(style:)`](chartsymbolshape/strokeborder(style_)~ab2b62.md)

### Type Properties

- [`asterisk`](chartsymbolshape/asterisk.md) — Asterisk symbol.
- [`circle`](chartsymbolshape/circle.md) — Circle symbol.
- [`cross`](chartsymbolshape/cross.md) — Cross symbol.
- [`diamond`](chartsymbolshape/diamond.md) — Diamond symbol.
- [`pentagon`](chartsymbolshape/pentagon.md) — Pentagon symbol.
- [`plus`](chartsymbolshape/plus.md) — Plus symbol.
- [`square`](chartsymbolshape/square.md) — Square symbol.
- [`triangle`](chartsymbolshape/triangle.md) — Triangle symbol.

## Relationships

### Inherits From

- [`Animatable`](../swiftui/animatable.md) — A type that describes how to animate a property of a view.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](../swiftui/shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

### Conforming Types

- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.

## See Also

### Mark configuration

- [`MarkStackingMethod`](markstackingmethod.md) — The ways in which you can stack marks in a chart.
- [`MarkDimension`](markdimension.md) — An individual dimension representing a mark’s width or height.
- [`InterpolationMethod`](interpolationmethod.md) — The ways in which line or area marks interpolate their data.
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.
- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
