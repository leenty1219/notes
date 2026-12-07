---
title: "HKQuantityType"
path: /documentation/healthkit/hkquantitytype
url: https://developer.apple.com/documentation/healthkit/hkquantitytype
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQuantityType

*Class*

A type that identifies samples that store numerical values.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKQuantityType
```

## Mentioned in

- [Saving data to HealthKit](saving-data-to-healthkit.md)

## Overview

The [`HKQuantityType`](hkquantitytype.md) class is a concrete subclass of the [`HKObjectType`](hkobjecttype.md) class. To create a quantity type instance, use the object type’s [`quantityType(forIdentifier:)`](hkobjecttype/quantitytype(foridentifier_)~fc1bb2.md) convenience method.

Use quantity types to:

- Request permission to read or write matching quantity samples.
- Create and share matching quantity samples.
- Query for matching quantity samples.

## Topics

### Creating Quantity Types

- [`init(_:)`](hkquantitytype/init(__)~00a2b9.md) — Creates a quantity type using the provided identifier.

### Accessing Quantity Type Data

- [`aggregationStyle`](hkquantitytype/aggregationstyle.md) — The aggregation style for the given quantity type.
- [`HKQuantityAggregationStyle`](hkquantityaggregationstyle.md) — Constant values that describe how quantities can be aggregated over time.
- [`is(compatibleWith:)`](hkquantitytype/is(compatiblewith_)~26b570.md) — Returns a Boolean value that indicates whether the quantity type is compatible with the given unit.

## Relationships

### Inherits From

- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Related Documentation

- [`HKQuantityTypeIdentifier`](hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.

### Object type subclasses

- [`HKCharacteristicType`](hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
- [`HKCategoryType`](hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKCorrelationType`](hkcorrelationtype.md) — A type that identifies samples that group multiple subsamples.
- [`HKActivitySummaryType`](hkactivitysummarytype.md) — A type that identifies activity summary objects.
- [`HKAudiogramSampleType`](hkaudiogramsampletype.md) — A type that identifies samples that contain audiogram data.
- [`HKElectrocardiogramType`](hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`HKSeriesType`](hkseriestype.md) — A type that indicates the data stored in a series sample.
- [`HKClinicalType`](hkclinicaltype.md) — A type that identifies samples that contain clinical record data.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKObjectType`](hkobjecttype.md) — An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.
- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.
