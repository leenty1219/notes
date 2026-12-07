---
title: "AnyChartSymbolShape"
path: /documentation/charts/anychartsymbolshape
url: https://developer.apple.com/documentation/charts/anychartsymbolshape
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AnyChartSymbolShape

*Structure*

A type-erased plotting shape.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct AnyChartSymbolShape
```

## Topics

### Initializers

- [`init(_:)`](anychartsymbolshape/init(__)~00a2b9.md)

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
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
