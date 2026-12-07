---
title: "HKSampleType"
path: /documentation/healthkit/hksampletype
url: https://developer.apple.com/documentation/healthkit/hksampletype
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKSampleType

*Class*

An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKSampleType
```

## Mentioned in

- [Saving data to HealthKit](saving-data-to-healthkit.md)

## Overview

The [`HKSampleType`](hksampletype.md) class is an abstract subclass of the [`HKObjectType`](hkobjecttype.md) class, used to represent data samples. Never instantiate an [`HKSampleType`](hksampletype.md) object directly. Instead, work with one of its concrete subclasses: [`HKCategoryType`](hkcategorytype.md), [`HKCorrelationType`](hkcorrelationtype.md), [`HKQuantityType`](hkquantitytype.md), or [`HKWorkoutType`](hkworkouttype.md) classes.

## Topics

### Checking the Duration Restriction

- [`isMinimumDurationRestricted`](hksampletype/isminimumdurationrestricted.md) — A Boolean value that indicates whether samples of this type have a minimum time interval between the start and end dates.
- [`minimumAllowedDuration`](hksampletype/minimumallowedduration.md) — The minimum duration if the sample type has a restricted duration.
- [`isMaximumDurationRestricted`](hksampletype/ismaximumdurationrestricted.md) — A Boolean value that indicates whether samples of this type have a maximum time interval between the start and end dates.
- [`maximumAllowedDuration`](hksampletype/maximumallowedduration.md) — The maximum duration if the sample type has a restricted duration.

### Checking on Recalibrating Estimates

- [`allowsRecalibrationForEstimates`](hksampletype/allowsrecalibrationforestimates.md) — A Boolean value that indicates whether HealthKit supports recalibrating the prediction algorithm used to produce estimates for this sample type.

## Relationships

### Inherits From

- [`HKObjectType`](hkobjecttype.md) — An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.

### Inherited By

- [`HKAudiogramSampleType`](hkaudiogramsampletype.md) — A type that identifies samples that contain audiogram data.
- [`HKCategoryType`](hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKClinicalType`](hkclinicaltype.md) — A type that identifies samples that contain clinical record data.
- [`HKCorrelationType`](hkcorrelationtype.md) — A type that identifies samples that group multiple subsamples.
- [`HKDocumentType`](hkdocumenttype.md) — A sample type used to create queries for documents.
- [`HKElectrocardiogramType`](hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`HKMedicationDoseEventType`](hkmedicationdoseeventtype.md)
- [`HKPrescriptionType`](hkprescriptiontype.md) — A type that identifies samples that store a prescription.
- [`HKQuantityType`](hkquantitytype.md) — A type that identifies samples that store numerical values.
- [`HKScoredAssessmentType`](hkscoredassessmenttype.md)
- [`HKSeriesType`](hkseriestype.md) — A type that indicates the data stored in a series sample.
- [`HKStateOfMindType`](hkstateofmindtype.md)
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.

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

### Object type subclasses

- [`HKCharacteristicType`](hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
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
