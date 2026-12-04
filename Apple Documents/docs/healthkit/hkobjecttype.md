---
title: "HKObjectType"
path: /documentation/healthkit/hkobjecttype
url: https://developer.apple.com/documentation/healthkit/hkobjecttype
kind: class
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKObjectType

*Class*

An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
class HKObjectType
```

## Mentioned in

- [Saving data to HealthKit](saving-data-to-healthkit.md)
- [About the HealthKit framework](about-the-healthkit-framework.md)

## Overview

The `HKObjectType` class is an abstract class. Don’t instantiate an `HKObjectType` object directly. Instead, instantiate one of the following concrete subclasses:

- [`HKActivitySummaryType`](hkactivitysummarytype.md)
- [`HKCategoryType`](hkcategorytype.md)
- [`HKCorrelationType`](hkcorrelationtype.md)
- [`HKCharacteristicType`](hkcharacteristictype.md)
- [`HKDocumentType`](hkdocumenttype.md)
- [`HKQuantityType`](hkquantitytype.md)
- [`HKSeriesType`](hkseriestype.md)
- [`HKWorkoutType`](hkworkouttype.md)

The `HKObjectType` class provides a convenience method to create each of these subclasses.

### Work with Object Types

Like many HealthKit classes, HealthKit object types aren’t extensible. Don’t subclass these classes.

Additionally, wherever possible, this class uses a single instance to represent all copies of the same type. For example, if you make two calls to the [`quantityType(forIdentifier:)`](hkobjecttype/quantitytype(foridentifier_)~fc1bb2.md) method with the same identifier, the system returns the same instance. Reusing object types helps reduce HealthKit’s overall memory usage.

## Topics

### Creating quantity types

- [`quantityType(forIdentifier:)`](hkobjecttype/quantitytype(foridentifier_)~fc1bb2.md) — Returns the shared quantity type for the provided identifier.
- [`HKQuantityTypeIdentifier`](hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.

### Creating category types

- [`categoryType(forIdentifier:)`](hkobjecttype/categorytype(foridentifier_)~36a0e4.md) — Returns the shared category type for the provided identifier.
- [`HKCategoryTypeIdentifier`](hkcategorytypeidentifier.md) — Identifiers for creating category types.

### Creating characteristic types

- [`characteristicType(forIdentifier:)`](hkobjecttype/characteristictype(foridentifier_)~6c5dc1.md) — Returns the shared characteristic type for the provided identifier.
- [`HKCharacteristicTypeIdentifier`](hkcharacteristictypeidentifier.md) — The identifiers that create characteristic type objects.

### Creating correlation types

- [`correlationType(forIdentifier:)`](hkobjecttype/correlationtype(foridentifier_)~725837.md) — Returns the shared correlation type for the provided identifier.
- [`HKCorrelationTypeIdentifier`](hkcorrelationtypeidentifier.md) — The identifiers that create correlation type objects.

### Creating workout types

- [`workoutType()`](hkobjecttype/workouttype().md) — Returns the shared [`HKWorkoutType`](hkworkouttype.md) object.

### Creating activity summary types

- [`activitySummaryType()`](hkobjecttype/activitysummarytype().md) — Returns the shared activity summary type.

### Creating electrocardiogram types

- [`electrocardiogramType()`](hkobjecttype/electrocardiogramtype().md) — Returns the shared electrocardiogram type.

### Creating audiogram sample types

- [`audiogramSampleType()`](hkobjecttype/audiogramsampletype().md) — Returns an audiogram sample type.

### Creating vision prescription types

- [`visionPrescriptionType()`](hkobjecttype/visionprescriptiontype().md) — Returns a shared vision prescription type object.

### Creating clinical record types

- [`clinicalType(forIdentifier:)`](hkobjecttype/clinicaltype(foridentifier_)~556eee.md) — Returns the shared clinical type for the provided identifier.

### Creating series types

- [`seriesType(forIdentifier:)`](hkobjecttype/seriestype(foridentifier_)~3327fc.md) — Returns the shared series type for the provided identifier.

### Creating document types

- [`documentType(forIdentifier:)`](hkobjecttype/documenttype(foridentifier_)~3ace96.md) — Returns the shared document type for the provided identifier.
- [`HKDocumentTypeIdentifier`](hkdocumenttypeidentifier.md) — The identifiers for documents.

### Getting property data

- [`identifier`](hkobjecttype/identifier.md) — A unique string identifying the HealthKit object type.
- [`requiresPerObjectAuthorization()`](hkobjecttype/requiresperobjectauthorization().md) — Returns a Boolean that indicates whether the data type requires per-object authorization.

### Initializers

- [`init(coder:)`](hkobjecttype/init(coder_)~4dd5ba.md)

### Type Methods

- [`medicationDoseEventType()`](hkobjecttype/medicationdoseeventtype().md)
- [`stateOfMindType()`](hkobjecttype/stateofmindtype().md)
- [`userAnnotatedMedicationType()`](hkobjecttype/userannotatedmedicationtype().md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`HKActivitySummaryType`](hkactivitysummarytype.md) — A type that identifies activity summary objects.
- [`HKCharacteristicType`](hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.
- [`HKUserAnnotatedMedicationType`](hkuserannotatedmedicationtype.md)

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
- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.
