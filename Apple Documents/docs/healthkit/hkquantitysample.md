---
title: "HKQuantitySample"
path: /documentation/healthkit/hkquantitysample
url: https://developer.apple.com/documentation/healthkit/hkquantitysample
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKQuantitySample

*Class*

A sample that represents a quantity, including the value and the units.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKQuantitySample
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)
- [Saving data to HealthKit](saving-data-to-healthkit.md)

## Overview

A quantity sample contains one or more [`HKQuantity`](hkquantity.md) objects. Each quantity represents a single piece of data with a single numeric value and the value’s associated units. For example, you can use quantity samples to record the user’s height, the user’s current heart rate, or the number of calories in a hamburger. HealthKit provides a wide range of quantity types, letting you track many different health and fitness features.

The [`HKQuantitySample`](hkquantitysample.md) class is a subclass of the [`HKSample`](hksample.md) class. Quantity samples are immutable; you set the sample’s properties when you create it, and they cannot change.

In iOS 13 and later and watchOS 6 and later, [`HKQuantitySample`](hkquantitysample.md) is an abstract superclass for the [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) and [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) concrete subclasses. The system automatically selects the correct subclass based on the [`HKQuantityType`](hkquantitytype.md) object used to create the sample.

### Extend Quantity Samples

Like many HealthKit classes, you should not subclass the [`HKQuantitySample`](hkquantitysample.md) class. You may extend this class by adding metadata with custom keys to save related data used by your app.

For more information, see [`init(type:quantity:start:end:metadata:)`](hkquantitysample/init(type_quantity_start_end_metadata_)~91b453.md).

## Topics

### Creating Quantity Samples

- [`init(type:quantity:start:end:)`](hkquantitysample/init(type_quantity_start_end_)~271aa0.md) — Returns a sample containing a numeric measurement.
- [`init(type:quantity:start:end:metadata:)`](hkquantitysample/init(type_quantity_start_end_metadata_)~91b453.md) — Returns a sample containing a numeric measurement with the provided metadata.
- [`init(type:quantity:start:end:device:metadata:)`](hkquantitysample/init(type_quantity_start_end_device_metadata_)~c20126.md) — Returns a sample containing a numeric measurement with the provided device and metadata.

### Getting Property Data

- [`quantity`](hkquantitysample/quantity.md) — The quantity for this sample.
- [`count`](hkquantitysample/count.md) — The number of quantities contained in this sample.
- [`quantityType`](hkquantitysample/quantitytype.md) — The quantity type for this sample.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathQuantity`](hkpredicatekeypathquantity.md) — The key path for accessing the sample’s quantity.
- [`HKPredicateKeyPathCount`](hkpredicatekeypathcount.md) — A key path for the sample’s count.

### Initializers

- [`init(type:quantity:startDate:endDate:)`](hkquantitysample/init(type_quantity_startdate_enddate_)~e024ac.md)
- [`init(type:quantity:startDate:endDate:device:metadata:)`](hkquantitysample/init(type_quantity_startdate_enddate_device_metadata_)~ac33a5.md)
- [`init(type:quantity:startDate:endDate:metadata:)`](hkquantitysample/init(type_quantity_startdate_enddate_metadata_)~17da16.md)

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

### Inherited By

- [`HKCumulativeQuantitySample`](hkcumulativequantitysample.md) — A sample that represents a cumulative quantity.
- [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) — A sample that represents a discrete quantity.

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
- [`HKDiscreteQuantitySample`](hkdiscretequantitysample.md) — A sample that represents a discrete quantity.
- [`HKCategorySample`](hkcategorysample.md) — A sample with values from a short list of possible values.
- [`HKCorrelation`](hkcorrelation.md) — A sample that groups multiple related samples into a single entry.
- [Units and quantities](units-and-quantities.md) — Objects used to specify a quantity for a given unit, and to convert between units.
- [Metadata Keys](metadata-keys.md) — Constants used to add metadata to objects stored in HealthKit.
