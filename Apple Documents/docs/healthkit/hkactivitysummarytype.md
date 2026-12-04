---
title: "HKActivitySummaryType"
path: /documentation/healthkit/hkactivitysummarytype
url: https://developer.apple.com/documentation/healthkit/hkactivitysummarytype
kind: class
module: HealthKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+"
---

# HKActivitySummaryType

*Class*

A type that identifies activity summary objects.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+

```swift
class HKActivitySummaryType
```

## Overview

Use the activity summary type to request permission to read [`HKActivitySummary`](hkactivitysummary.md) objects from the HealthKit store. To create an activity summary type, use the [`HKObjectType`](hkobjecttype.md) class’s [`activitySummaryType()`](hkobjecttype/activitysummarytype().md) convenience method.

> **Note**
>
>  Although you can request permission to read [`HKActivitySummary`](hkactivitysummary.md) objects, you can’t request permission to share them. For more information, see [`requestAuthorization(toShare:read:completion:)`](hkhealthstore/requestauthorization(toshare_read_completion_)~459cf3.md).

The [`HKActivitySummaryType`](hkactivitysummarytype.md) class is a concrete subclass of the [`HKObjectType`](hkobjecttype.md) class. Like many HealthKit classes, activity summary types aren’t extensible and you shouldn’t subclass them.

### Access and Modify Activity Summaries

Any workouts that you save to the HealthKit store may affect that day’s summary. For more information, see [`HKWorkout`](hkworkout.md).

To query for activity summary objects, use an [`HKActivitySummaryQuery`](hkactivitysummaryquery.md). You can also create your own [`HKActivitySummary`](hkactivitysummary.md) objects (for example, to display in an [`HKActivityRingView`](../healthkitui/hkactivityringview.md)), but you can’t save them to the HealthKit store.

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

- [`HKActivitySummary`](hkactivitysummary.md) — An object that contains the move, exercise, and stand data for a given day.
- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKActivityRingView`](../healthkitui/hkactivityringview.md) — A view that uses the Move, Exercise, and Stand activity rings to display data from a HealthKit activity summary object.

### Object type subclasses

- [`HKCharacteristicType`](hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
- [`HKQuantityType`](hkquantitytype.md) — A type that identifies samples that store numerical values.
- [`HKCategoryType`](hkcategorytype.md) — A type that identifies samples that contain a value from a small set of possible values.
- [`HKCorrelationType`](hkcorrelationtype.md) — A type that identifies samples that group multiple subsamples.
- [`HKAudiogramSampleType`](hkaudiogramsampletype.md) — A type that identifies samples that contain audiogram data.
- [`HKElectrocardiogramType`](hkelectrocardiogramtype.md) — A type that identifies samples containing electrocardiogram data.
- [`HKSeriesType`](hkseriestype.md) — A type that indicates the data stored in a series sample.
- [`HKClinicalType`](hkclinicaltype.md) — A type that identifies samples that contain clinical record data.
- [`HKWorkoutType`](hkworkouttype.md) — A type that identifies samples that store information about a workout.
- [`HKObjectType`](hkobjecttype.md) — An abstract superclass with subclasses that identify a specific type of data for the HealthKit store.
- [`HKSampleType`](hksampletype.md) — An abstract superclass for all classes that identify a specific type of sample when working with the HealthKit store.
