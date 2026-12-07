---
title: "BasicChartSymbolShape"
path: /documentation/charts/basicchartsymbolshape
url: https://developer.apple.com/documentation/charts/basicchartsymbolshape
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# BasicChartSymbolShape

*Structure*

A basic chart symbol shape.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct BasicChartSymbolShape
```

## Topics

### Instance Methods

- [`strokeBorder(lineWidth:)`](basicchartsymbolshape/strokeborder(linewidth_)~654822.md) — Creates a stroked symbol shape by inner-stroking the basic symbol shape.

## Relationships

### Conforms To

- [`Animatable`](../swiftui/animatable.md) — A type that describes how to animate a property of a view.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Shape`](../swiftui/shape.md) — A 2D shape that you can use when drawing a view.
- [`View`](../swiftui/view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Mark configuration

- [`MarkStackingMethod`](markstackingmethod.md) — The ways in which you can stack marks in a chart.
- [`MarkDimension`](markdimension.md) — An individual dimension representing a mark’s width or height.
- [`InterpolationMethod`](interpolationmethod.md) — The ways in which line or area marks interpolate their data.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
