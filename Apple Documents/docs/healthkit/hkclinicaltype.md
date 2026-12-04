---
title: "HKClinicalType"
path: /documentation/healthkit/hkclinicaltype
url: https://developer.apple.com/documentation/healthkit/hkclinicaltype
kind: class
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKClinicalType

*Class*

A type that identifies samples that contain clinical record data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
class HKClinicalType
```

## Topics

### Creating Clinical Types

- [`init(_:)`](hkclinicaltype/init(__)~00a2b9.md) — Creates a clinical type using the provided identifier.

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

- [`HKClinicalRecord`](hkclinicalrecord.md) — A sample that stores a clinical record.
- [`allergyRecord`](hkclinicaltypeidentifier/allergyrecord.md) — A type identifier for records of allergic or intolerant reactions.
- [`conditionRecord`](hkclinicaltypeidentifier/conditionrecord.md) — A type identifier for records of a condition, problem, diagnosis, or other event.
- [`immunizationRecord`](hkclinicaltypeidentifier/immunizationrecord.md) — A type identifier for records of the current or historical administration of vaccines.
- [`labResultRecord`](hkclinicaltypeidentifier/labresultrecord.md) — A type identifier for records of lab results.
- [`medicationRecord`](hkclinicaltypeidentifier/medicationrecord.md) — A type identifier for records of medication.
- [`procedureRecord`](hkclinicaltypeidentifier/procedurerecord.md) — A type identifier for records of procedures.
- [`vitalSignRecord`](hkclinicaltypeidentifier/vitalsignrecord.md) — A type identifier for records of vital signs.

### Object type subclasses

- [`HKCharacteristicType`](hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
- [`HKQuantityType`](hkquantitytype.md) — A type that identifies samples that store numerical values.
- [`HKCategoryType`](hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKCorrelationType`](hkcorrelationtype.md) — A type that identifies samples that group multiple subsamples.
- [`HKActivitySummaryType`](hkactivitysummarytype.md) — A type that identifies activity summary objects.
- [`HKAudiogramSampleType`](hkaudiogramsampletype.md) — A type that identifies samples that contain audiogram data.
- [`HKElectrocardiogramType`](hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`HKSeriesType`](hkseriestype.md) — A type that indicates the data stored in a series sample.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKObjectType`](hkobjecttype.md) — An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.
- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.
