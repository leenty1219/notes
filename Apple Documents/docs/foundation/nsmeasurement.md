---
title: "NSMeasurement"
path: /documentation/foundation/nsmeasurement
url: https://developer.apple.com/documentation/foundation/nsmeasurement
kind: class
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# NSMeasurement

*Class*

A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
class NSMeasurement
```

## Overview

Use this object in Swift when you need reference semantics or other Foundation-specific behavior.

An [`NSMeasurement`](nsmeasurement.md) object represents a quantity and unit of measure. The [`NSMeasurement`](nsmeasurement.md) class provides a programmatic interface to converting measurements into different units, as well as calculating the sum or difference between two measurements.

[`NSMeasurement`](nsmeasurement.md) objects are initialized with an [`Unit`](unit.md) object and `double` value. [`NSMeasurement`](nsmeasurement.md) objects are immutable, and cannot be changed after being created.

You can use the [`MeasurementFormatter`](measurementformatter.md) class to create localized string representations of [`NSMeasurement`](nsmeasurement.md) objects.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Measurement`](measurement.md) structure, which bridges to the [`NSMeasurement`](nsmeasurement.md) class. For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating Measurements

- [`init(doubleValue:unit:)`](nsmeasurement/init(doublevalue_unit_)~d0020f.md) — Initializes a new measurement with a specified double-precision floating-point value and unit.

### Accessing Unit and Value

- [`unit`](nsmeasurement/unit.md) — The unit of measure.
- [`doubleValue`](nsmeasurement/doublevalue.md) — The measurement value, represented as a double-precision floating-point number.

### Converting to Other Units

- [`canBeConverted(to:)`](nsmeasurement/canbeconverted(to_)~0a3eff.md) — Indicates whether the measurement can be converted to the given unit.
- [`converting(to:)`](nsmeasurement/converting(to_)~25bb91.md) — Returns a measurement created by converting the receiver to the specified unit.

### Operating on Measurements

- [`adding(_:)`](nsmeasurement/adding(__)~2866f2.md) — Returns a new measurement by adding the receiver to the specified measurement.
- [`subtracting(_:)`](nsmeasurement/subtracting(__)~16d7a3.md) — Returns a new measurement by subtracting the specified measurement from the receiver.

### Initializers

- [`init(coder:)`](nsmeasurement/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Essentials

- [`Measurement`](measurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`Unit`](unit.md) — An abstract class representing a unit of measure.
- [`Dimension`](dimension.md) — An abstract class representing a dimensional unit of measure.
