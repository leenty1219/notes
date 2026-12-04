---
title: "HKDiscreteQuantitySample"
path: /documentation/healthkit/hkdiscretequantitysample
url: https://developer.apple.com/documentation/healthkit/hkdiscretequantitysample
kind: class
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKDiscreteQuantitySample

*Class*

A sample that represents a discrete quantity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class HKDiscreteQuantitySample
```

## Mentioned in

- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)

## Overview

A quantity sample contains one or more [`HKQuantity`](hkquantity.md) objects. Each quantity represents a single piece of data with a single numeric value and the value’s associated units. Use these samples to store data representing independent measurements, such as height, heart rate, or temperature.

The [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) class is a concrete subclass of the [`HKQuantitySample`](hkquantitysample.md) class. Discrete quantity samples are immutable; you set the sample’s properties when you create it, and they cannot change.

### Extend Discrete Quantity Samples

Like many HealthKit classes, you should not subclass the [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) class. You may extend this class by adding metadata with custom keys to save related data used by your app.

For more information, see [`init(type:quantity:start:end:metadata:)`](hkquantitysample/init(type_quantity_start_end_metadata_)~91b453.md).

## Topics

### Accessing Calculated Values

- [`averageQuantity`](hkdiscretequantitysample/averagequantity.md) — The average of all quantities contained by the sample.
- [`maximumQuantity`](hkdiscretequantitysample/maximumquantity.md) — The maximum quantity contained by the sample.
- [`minimumQuantity`](hkdiscretequantitysample/minimumquantity.md) — The minimum value contained by the sample.
- [`mostRecentQuantity`](hkdiscretequantitysample/mostrecentquantity.md) — The most recent quantity contained by the sample.
- [`mostRecentQuantityDateInterval`](hkdiscretequantitysample/mostrecentquantitydateinterval.md) — The date interval for the most recent quantity contained by the sample.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathMin`](hkpredicatekeypathmin.md) — The key path for the sample’s minimum quantity.
- [`HKPredicateKeyPathAverage`](hkpredicatekeypathaverage.md) — The key path for the sample’s average quantity.
- [`HKPredicateKeyPathMax`](hkpredicatekeypathmax.md) — The key path for the sample’s maximum quantity.
- [`HKPredicateKeyPathMostRecent`](hkpredicatekeypathmostrecent.md) — The key path for the sample’s most recent quantity.
- [`HKPredicateKeyPathMostRecentStartDate`](hkpredicatekeypathmostrecentstartdate.md) — The key path for the start date of the sample’s most recent quantity.
- [`HKPredicateKeyPathMostRecentEndDate`](hkpredicatekeypathmostrecentenddate.md) — The key path for the end date of the sample’s most recent quantity.
- [`HKPredicateKeyPathMostRecentDuration`](hkpredicatekeypathmostrecentduration.md) — A key path for the duration of the sample’s most recent quantity.

## Relationships

### Inherits From

- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.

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

- [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) — A sample that represents a cumulative quantity.
- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKCategorySample`](hkcategorysample.md) — A sample with values from a short list of possible values.
- [`HKCorrelation`](hkcorrelation.md) — A sample that groups multiple related samples into a single entry.
- [Units and quantities](units-and-quantities.md) — Objects used to specify a quantity for a given unit, and to convert between units.
- [Metadata Keys](metadata-keys.md) — Constants used to add metadata to objects stored in HealthKit.
