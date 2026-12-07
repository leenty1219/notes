---
title: "HKCharacteristicType"
path: /documentation/healthkit/hkcharacteristictype
url: https://developer.apple.com/documentation/healthkit/hkcharacteristictype
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKCharacteristicType

*Class*

A type that represents data that doesn’t typically change over time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKCharacteristicType
```

## Overview

The [`HKCharacteristicType`](hkcharacteristictype.md) class is a concrete subclass of the [`HKObjectType`](hkobjecttype.md) class. To create a characteristic type instance, use the object type’s [`characteristicType(forIdentifier:)`](hkobjecttype/characteristictype(foridentifier_)~6c5dc1.md) convenience method.

Unlike the other object types, characteristic types cannot be used to create and save new HealthKit objects. Instead, users must enter and edit their characteristic data using the Health app. Similarly, you cannot create queries for characteristic types. Instead, use the HealthKit store to access the data (see Reading characteristic data).

HealthKit provides five characteristic types: biological sex, blood type, birthdate, Fitzpatrick skin type, and wheelchair use. These types are used only when asking for permission to read data from the HealthKit store.

## Topics

### Creating Characteristic Types

- [`init(_:)`](hkcharacteristictype/init(__)~00a2b9.md) — Creates a characteristic type using the provided identifier.

## Relationships

### Inherits From

- [`HKObjectType`](hkobjecttype.md) — An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.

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

- [`HKCharacteristicTypeIdentifier`](hkcharacteristictypeidentifier.md) — The identifiers that create characteristic type objects.

### Object type subclasses

- [`HKQuantityType`](hkquantitytype.md) — A type that identifies samples that store numerical values.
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
