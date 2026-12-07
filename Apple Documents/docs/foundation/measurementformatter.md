---
title: "MeasurementFormatter"
path: /documentation/foundation/measurementformatter
url: https://developer.apple.com/documentation/foundation/measurementformatter
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# MeasurementFormatter

*Class*

A formatter that provides localized representations of units and measurements.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class MeasurementFormatter
```

## Overview

You use the [`string(from:)`](measurementformatter/string(from_)-wt9y~9c109a.md) method to create a localized representation of an [`NSMeasurement`](nsmeasurement.md) object, and you use the [`string(from:)`](measurementformatter/string(from_)-4hwjz~e19c3a.md) method to create a localized representation of an [`Unit`](unit.md) object. The formatter takes into account the specified [`locale`](measurementformatter/locale.md), [`unitStyle`](measurementformatter/unitstyle.md), and [`unitOptions`](measurementformatter/unitoptions-swift.property.md) when producing string representations of units and measurements.

> **Tip**
>
>  In Swift, you can use [`Measurement.FormatStyle`](measurement/formatstyle.md) rather than [`MeasurementFormatter`](measurementformatter.md). The [`FormatStyle`](formatstyle.md) API offers a declarative idiom for customizing the formatting of various types. Also, Foundation caches identical [`FormatStyle`](formatstyle.md) instances, so you don’t need to pass them around your app, or risk wasting memory with duplicate formatters.

## Topics

### Specifying the Format

- [`unitOptions`](measurementformatter/unitoptions-swift.property.md) — The options for how the unit is formatted.
- [`MeasurementFormatter.UnitOptions`](measurementformatter/unitoptions-swift.struct.md) — Measurement formatter options.
- [`unitStyle`](measurementformatter/unitstyle.md) — The unit style.
- [`locale`](measurementformatter/locale.md) — The locale of the formatter.
- [`numberFormatter`](measurementformatter/numberformatter.md) — The number formatter used to format the quantity of a measurement.

### Converting Measurements

- [`string(from:)`](measurementformatter/string(from_)-wt9y~9c109a.md) — Creates and returns a localized string representation of the provided measurement.
- [`string(from:)`](measurementformatter/string(from_)-6rcb1~d0bc18.md) — Creates and returns a localized string representation of the provided measurement.
- [`string(from:)`](measurementformatter/string(from_)-4hwjz~e19c3a.md) — Creates and returns a localized string representation of the provided unit of measure.

## Relationships

### Inherits From

- [`Formatter`](formatter.md) — An abstract class that declares an interface for objects that create, interpret, and validate the textual representation of values.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
