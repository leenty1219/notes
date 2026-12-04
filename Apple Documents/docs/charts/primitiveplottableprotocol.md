---
title: "PrimitivePlottableProtocol"
path: /documentation/charts/primitiveplottableprotocol
url: https://developer.apple.com/documentation/charts/primitiveplottableprotocol
kind: protocol
module: Swift Charts
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# PrimitivePlottableProtocol

*Protocol*

A type that represents the primitive plottable types supported by the framework. Don’t use this type directly.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
protocol PrimitivePlottableProtocol : Plottable where Self == Self.PrimitivePlottable
```

## Overview

A primitive plottable type is a numeric type like a [`Float`](../swift/float.md) or [`UInt32`](../swift/uint32.md) for quantitative values, [`Date`](../foundation/date.md) for temporal values, or [`String`](../swift/string.md) for categorical values.

Primitive plottable types conform to the [`Plottable`](plottable.md) protocol.

## Relationships

### Inherits From

- [`Plottable`](plottable.md) — A type that can serve as data to plot in a chart.
