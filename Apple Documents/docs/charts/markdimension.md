---
title: "MarkDimension"
path: /documentation/charts/markdimension
url: https://developer.apple.com/documentation/charts/markdimension
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# MarkDimension

*Structure*

An individual dimension representing a mark’s width or height.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct MarkDimension
```

## Topics

### Supporting types

- [`MarkDimensions`](markdimensions.md)

### Initializers

- [`init(floatLiteral:)`](markdimension/init(floatliteral_)~a3d5c2.md) — Creates a constant width or height from a floating point value.
- [`init(integerLiteral:)`](markdimension/init(integerliteral_)~bb979d.md) — Creates a constant width or height from an integer.

### Type Properties

- [`automatic`](markdimension/automatic.md) — A dimension that determines its value automatically.

### Type Methods

- [`fixed(_:)`](markdimension/fixed(__)~4292f5.md) — A constant dimension.
- [`inset(_:)`](markdimension/inset(__)~74ea66.md) — A dimension that’s the step size minus the specified inset value on each side.
- [`ratio(_:)`](markdimension/ratio(__)~025857.md) — A dimension that’s proportional to the scale step size, using the specified ratio.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByFloatLiteral`](../swift/expressiblebyfloatliteral.md) — A type that can be initialized with a floating-point literal.
- [`ExpressibleByIntegerLiteral`](../swift/expressiblebyintegerliteral.md) — A type that can be initialized with an integer literal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Mark configuration

- [`MarkStackingMethod`](markstackingmethod.md) — The ways in which you can stack marks in a chart.
- [`InterpolationMethod`](interpolationmethod.md) — The ways in which line or area marks interpolate their data.
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
