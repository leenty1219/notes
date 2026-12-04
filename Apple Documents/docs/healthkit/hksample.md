---
title: "HKSample"
path: /documentation/healthkit/hksample
url: https://developer.apple.com/documentation/healthkit/hksample
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKSample

*Class*

A HealthKit sample represents a piece of data associated with a start and end time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKSample
```

## Mentioned in

- [About the HealthKit framework](about-the-healthkit-framework.md)
- [Saving data to HealthKit](saving-data-to-healthkit.md)
- [Accessing condensed workout samples](accessing-condensed-workout-samples.md)
- [Dividing a HealthKit workout into activities](dividing-a-healthkit-workout-into-activities.md)

## Overview

The `HKSample` class is an abstract class. You should never instantiate a `HKSample` object directly. Instead, you always work with one of its concrete subclasses: [`HKCategorySample`](hkcategorysample.md), [`HKQuantitySample`](hkquantitysample.md), [`HKCorrelation`](hkcorrelation.md), or [`HKWorkout`](hkworkout.md) classes.

HealthKit samples are all immutable: You set the sample’s properties when you create it, and they cannot change.

If the sample represents data over a duration, the start time must be earlier than the end time. If the sample represents data at a particular instant, the start and end times can be the same.

## Topics

### Accessing the Sample’s Data

- [`startDate`](hksample/startdate.md) — The sample’s start date.
- [`endDate`](hksample/enddate.md) — The sample’s end date.
- [`hasUndeterminedDuration`](hksample/hasundeterminedduration.md) — Indicates whether the sample has an unknown duration.
- [`sampleType`](hksample/sampletype.md) — The sample type.

### Specifying Sort Identifiers

- [`HKSampleSortIdentifierStartDate`](hksamplesortidentifierstartdate.md) — A constant for sorting samples based on their start date.
- [`HKSampleSortIdentifierEndDate`](hksamplesortidentifierenddate.md) — A constant for sorting samples based on their end date.

### Specifying Predicate Key Paths

- [`HKPredicateKeyPathStartDate`](hkpredicatekeypathstartdate.md) — The key path for accessing the sample’s start date.
- [`HKPredicateKeyPathEndDate`](hkpredicatekeypathenddate.md) — The key path for accessing the sample’s end date.

## Relationships

### Inherits From

- [`HKObject`](hkobject.md) — A piece of data that can be stored inside the HealthKit store.

### Inherited By

- [`HKAudiogramSample`](hkaudiogramsample.md) — A sample that stores an audiogram.
- [`HKCategorySample`](hkcategorysample.md) — A sample with values from a short list of possible values.
- [`HKClinicalRecord`](hkclinicalrecord.md) — A sample that stores a clinical record.
- [`HKCorrelation`](hkcorrelation.md) — A sample that groups multiple related samples into a single entry.
- [`HKDocumentSample`](hkdocumentsample.md) — An abstract class that represents a health document in the HealthKit store.
- [`HKElectrocardiogram`](hkelectrocardiogram.md) — A sample for electrocardiogram data.
- [`HKMedicationDoseEvent`](hkmedicationdoseevent.md)
- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKScoredAssessment`](hkscoredassessment.md)
- [`HKSeriesSample`](hkseriessample.md) — An abstract base class that defines samples that contain a series of items.
- [`HKStateOfMind`](hkstateofmind.md)
- [`HKVerifiableClinicalRecord`](hkverifiableclinicalrecord.md) — A sample that represents the contents of a SMART Health Card or EU Digital COVID Certificate.
- [`HKVisionPrescription`](hkvisionprescription.md) — A sample that stores a vision prescription.
- [`HKWorkout`](hkworkout.md) — A workout sample that stores information about a single physical activity.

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

### Abstract superclasses

- [`HKQuantitySample`](hkquantitysample.md) — A sample that represents a quantity, including the value and the units.
- [`HKObject`](hkobject.md) — A piece of data that can be stored inside the HealthKit store.
