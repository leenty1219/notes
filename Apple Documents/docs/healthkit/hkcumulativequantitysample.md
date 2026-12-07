---
title: "HKCumulativeQuantitySample"
path: /documentation/healthkit/hkcumulativequantitysample
url: https://developer.apple.com/documentation/healthkit/hkcumulativequantitysample
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKCumulativeQuantitySample

*Class*

A sample that represents a cumulative quantity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKCumulativeQuantitySample
```

## Mentioned in

- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)

## Overview

A quantity sample contains one or more [`HKQuantity`](hkquantity.md) objects. Each quantity represents a single piece of data with a single numeric value and the value’s associated units. Use these samples to store data that accumulates over time, such as step count, active energy burned, or walking distance.

The [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) class is a concrete subclass of the [`HKQuantitySample`](hkquantitysample.md) class. Cumulative quantity samples are immutable; you set the sample’s properties when you create it, and they cannot change.

### Extend Cumulative Quantity Samples

Like many HealthKit classes, you should not subclass the [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) class. You may extend this class by adding metadata with custom keys to save related data used by your app.

For more information, see [`init(type:quantity:start:end:metadata:)`](hkquantitysample/init(type_quantity_start_end_metadata_)~91b453.md).

## Topics

### Accessing Calculated Data

- [`sumQuantity`](hkcumulativequantitysample/sumquantity.md) — The sum of all the quantities contained by the sample.

## Relationships

### Inherits From

- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.

### Inherited By

- [`HKCumulativeQuantitySeriesSample`](hkcumulativequantityseriessample.md) — A sample representing a series of cumulative quantity values. *(deprecated)*

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Basic samples

- [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) — A sample that represents a discrete quantity.
- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKCategorySample`](hkcategorysample.md) — A sample with values from a short list of possible values.
- [`HKCorrelation`](hkcorrelation.md) — A sample that groups multiple related samples into a single entry.
- [Units and quantities](units-and-quantities.md) — Objects used to specify a quantity for a given unit, and to convert between units.
- [Metadata Keys](metadata-keys.md) — Constants used to add metadata to objects stored in HealthKit.
