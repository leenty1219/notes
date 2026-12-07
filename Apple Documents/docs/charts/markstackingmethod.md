---
title: "MarkStackingMethod"
path: /documentation/charts/markstackingmethod
url: https://developer.apple.com/documentation/charts/markstackingmethod
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MarkStackingMethod

*Structure*

The ways in which you can stack marks in a chart.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct MarkStackingMethod
```

## Topics

### Type Properties

- [`center`](markstackingmethod/center.md) — Stack marks using a center offset.
- [`normalized`](markstackingmethod/normalized.md) — Create normalized stacked bar and area charts.
- [`standard`](markstackingmethod/standard.md) — Stack marks starting at zero.
- [`unstacked`](markstackingmethod/unstacked.md) — Don’t stack marks.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Mark configuration

- [`MarkDimension`](markdimension.md) — An individual dimension representing a mark’s width or height.
- [`InterpolationMethod`](interpolationmethod.md) — The ways in which line or area marks interpolate their data.
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
