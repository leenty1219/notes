---
title: "AxisValue"
path: /documentation/charts/axisvalue
url: https://developer.apple.com/documentation/charts/axisvalue
kind: struct
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AxisValue

*Structure*

A value for an axis mark.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct AxisValue
```

## Topics

### Instance Properties

- [`count`](axisvalue/count.md) — The number of values on this axis.
- [`index`](axisvalue/index.md) — The index of the value along the axis.

### Instance Methods

- [`as(_:)`](axisvalue/as(__)~9661e1.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Axis marks

- [`AxisMark`](axismark.md) — A type that serves as the basic building block for the elements of an axis.
- [`AxisTick`](axistick.md) — A mark that a chart draws on an axis to indicate a reference point along that axis.
- [`AxisGridLine`](axisgridline.md) — A line that a chart draws across its plot area to indicate a reference point along a particular axis.
- [`AxisValueLabel`](axisvaluelabel.md) — A label that describes the value for an axis mark.
- [`AnyAxisMark`](anyaxismark.md) — A type-erased axis mark.
- [`AxisMarkBuilder`](axismarkbuilder.md) — A result builder that constructs axis marks and overrides default marks.
