---
title: "HKCorrelation"
path: /documentation/healthkit/hkcorrelation
url: https://developer.apple.com/documentation/healthkit/hkcorrelation
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKCorrelation

*Class*

A sample that groups multiple related samples into a single entry.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKCorrelation
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)
- [Saving data to HealthKit](saving-data-to-healthkit.md)

## Overview

HealthKit uses correlations to represent both blood pressure and food.

- Blood pressure correlations always include two quantity samples, representing the systolic and diastolic values.
- Food correlations can contain a wide range of dietary information about the food, including information about the fat, protein, carbohydrates, energy, and vitamins consumed.

In general, a food correlation should include at least a [`dietaryEnergyConsumed`](hkquantitytypeidentifier/dietaryenergyconsumed.md) sample. You can also add nutritional quantity samples for any other items you want to track. Use the [`HKMetadataKeyFoodType`](hkmetadatakeyfoodtype.md) key to indicate the food’s name.

The [`HKCorrelation`](hkcorrelation.md) class is a concrete subclass of the [`HKSample`](hksample.md) class. Correlations are immutable: You set the correlation’s properties when the object is first created, and they cannot change.

### Extend Correlation Samples

As with many HealthKit classes, don’t subclass the [`HKCorrelation`](hkcorrelation.md) class. You can extend the correlation class by adding metadata with custom keys as appropriate for your app.

For more information, see the [`init(type:start:end:objects:metadata:)`](hkcorrelation/init(type_start_end_objects_metadata_)~7f9de0.md) method.

## Topics

### Creating Correlations

- [`init(type:start:end:objects:)`](hkcorrelation/init(type_start_end_objects_)~372861.md) — Instantiates and returns a new correlation instance.
- [`init(type:start:end:objects:metadata:)`](hkcorrelation/init(type_start_end_objects_metadata_)~7f9de0.md) — Instantiates and returns a new correlation instance with the provided metadata.
- [`init(type:start:end:objects:device:metadata:)`](hkcorrelation/init(type_start_end_objects_device_metadata_)~1f70a7.md) — Instantiates and returns a new correlation instance with the provided device and metadata.

### Getting Correlation Data

- [`correlationType`](hkcorrelation/correlationtype.md) — The type for this correlation.
- [`objects`](hkcorrelation/objects.md) — The set of sample objects that make up the correlation.
- [`objects(for:)`](hkcorrelation/objects(for_)~eca8dc.md) — Returns a set containing all the objects of the specified type in the correlation.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathCorrelation`](hkpredicatekeypathcorrelation.md) — The key path for accessing the object’s correlation inside a predicate format string.

### Initializers

- [`init(type:startDate:endDate:objects:)`](hkcorrelation/init(type_startdate_enddate_objects_)~15f3d5.md)
- [`init(type:startDate:endDate:objects:device:metadata:)`](hkcorrelation/init(type_startdate_enddate_objects_device_metadata_)~be453a.md)
- [`init(type:startDate:endDate:objects:metadata:)`](hkcorrelation/init(type_startdate_enddate_objects_metadata_)~60477f.md)

## Relationships

### Inherits From

- [`HKSample`](hksample.md) — A HealthKit sample represents a piece of data associated with a start and end time.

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
- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKCategorySample`](hkcategorysample.md) — A sample with values from a short list of possible values.
- [Units and quantities](units-and-quantities.md) — Objects used to specify a quantity for a given unit, and to convert between units.
- [Metadata Keys](metadata-keys.md) — Constants used to add metadata to objects stored in HealthKit.
