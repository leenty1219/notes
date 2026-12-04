---
title: "InterpolationMethod"
path: /documentation/charts/interpolationmethod
url: https://developer.apple.com/documentation/charts/interpolationmethod
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# InterpolationMethod

*Structure*

The ways in which line or area marks interpolate their data.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen struct InterpolationMethod
```

## Topics

### Type Properties

- [`cardinal`](interpolationmethod/cardinal.md) — Interpolate data points with cardinal spline.
- [`catmullRom`](interpolationmethod/catmullrom.md) — Interpolate data points with Catmull-Rom spline.
- [`linear`](interpolationmethod/linear.md) — Interpolate data points linearly.
- [`monotone`](interpolationmethod/monotone.md) — Interpolate data points with a cubic spline that preserves monotonicity of the data.
- [`stepCenter`](interpolationmethod/stepcenter.md) — Interpolate data points with a step, or piece-wise constant function, where the data point is at the center of the step.
- [`stepEnd`](interpolationmethod/stepend.md) — Interpolate data points with a step, or piece-wise constant function, where the data point is at the end of the step.
- [`stepStart`](interpolationmethod/stepstart.md) — Interpolate data points with a step, or piece-wise constant function, where the data point is at the start of the step.

### Type Methods

- [`cardinal(tension:)`](interpolationmethod/cardinal(tension_)~6bf567.md) — Interpolate data points with cardinal spline, using the given tension parameter.
- [`catmullRom(alpha:)`](interpolationmethod/catmullrom(alpha_)~1cc54b.md) — Interpolate data points with Catmull-Rom spline, using the given alpha parameter.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Mark configuration

- [`MarkStackingMethod`](markstackingmethod.md) — The ways in which you can stack marks in a chart.
- [`MarkDimension`](markdimension.md) — An individual dimension representing a mark’s width or height.
- [`BasicChartSymbolShape`](basicchartsymbolshape.md) — A basic chart symbol shape.
- [`ChartSymbolShape`](chartsymbolshape.md) — A type that can act as a shape for the marks that you add to a chart.
- [`AnyChartSymbolShape`](anychartsymbolshape.md) — A type-erased plotting shape.
