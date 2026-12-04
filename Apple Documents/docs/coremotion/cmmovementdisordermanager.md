---
title: "CMMovementDisorderManager"
path: /documentation/coremotion/cmmovementdisordermanager
url: https://developer.apple.com/documentation/coremotion/cmmovementdisordermanager
kind: class
module: Core Motion
platforms: "watchOS 5.0+"
---

# CMMovementDisorderManager

*Class*

A manager for recording and querying movement disorder data.

**Availability:** watchOS 5.0+

```swift
class CMMovementDisorderManager
```

## Mentioned in

- [Getting movement disorder symptom data](getting-movement-disorder-symptom-data.md)

## Overview

> **Important**
>
>  Only collect data from patients clinically diagnosed with a movement disorder. This API is not designed to collect data from users who have not been diagnosed with a movement disorder. All medical decisions should be made through the guidance of a licensed clinician. For more information, see [Adhering to the movement disorder data collection requirements](adhering-to-the-movement-disorder-data-collection-requirements.md).

Use `CMMovementDisorderManager` to measure a resting Parkinsonian tremor in the 3-7 Hz range and choreiform dyskinetic symptoms. When collecting data, the user should wear Apple Watch on their most affected arm.

`CMMovementDisorderManager` requires an entitlement from Apple. To apply for the entitlement, see [Movement Disorder Entitlement Request](https://developer.apple.com/contact/request/movement-disorder-api-entitlement/).

> **Important**
>
>  To use this API, you must include the [`NSMotionUsageDescription`](../bundleresources/information-property-list/nsmotionusagedescription.md) key in your app’s `Info.plist` file and provide a usage description string for this key. The usage description appears in the prompt that the user must accept the first time the system asks the user to access motion data for your app. If you don’t include a usage description string, your app crashes when you call this API.

## Topics

### Checking Availablility

- [`isAvailable()`](cmmovementdisordermanager/isavailable().md) — A Boolean value indicating whether the current device supports the movement disorder manager.
- [`authorizationStatus()`](cmmovementdisordermanager/authorizationstatus().md) — A value indicating whether the user has authorized the app to monitor and query for movement disorder data.
- [`version()`](cmmovementdisordermanager/version().md) — Returns a string that describes the movement disorder algorithm’s current version.

### Recording Movement Disorders

- [`monitorKinesias(forDuration:)`](cmmovementdisordermanager/monitorkinesias(forduration_)~aea493.md) — Calculate and store tremor and dyskinetic symptom results for the duration of the specified time interval.
- [`monitorKinesiasExpirationDate()`](cmmovementdisordermanager/monitorkinesiasexpirationdate().md) — Returns the expiration date for the most recent monitoring period.

### Querying for Movement Disorders

- [`queryTremor(from:to:withHandler:)`](cmmovementdisordermanager/querytremor(from_to_withhandler_)~eea623.md) — Query for tremor results from the provided time interval.
- [`CMTremorResultHandler`](cmtremorresulthandler.md) — A completion handler for accessing and processing tremor results.
- [`queryDyskineticSymptom(from:to:withHandler:)`](cmmovementdisordermanager/querydyskineticsymptom(from_to_withhandler_)~1e1c4d.md) — Query for dyskinetic symptoms from the provided time interval.
- [`CMDyskineticSymptomResultHandler`](cmdyskineticsymptomresulthandler.md) — A completion handler for processing dyskinetic symptom results.
- [`lastProcessedDate()`](cmmovementdisordermanager/lastprocesseddate().md) — Returns the date of the most recently calculated results.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Movement disorder

- [Getting movement disorder symptom data](getting-movement-disorder-symptom-data.md) — Retrieve data from the Apple Watch’s movement disorder manager.
- [Adhering to the movement disorder data collection requirements](adhering-to-the-movement-disorder-data-collection-requirements.md) — Ensure that your users understand and have control over the data your app collects.
- [Movement disorder algorithm changelog](movement-disorder-algorithm-changelog.md) — A chronological log of notable changes to the movement disorder algorithm.
- [`CMTremorResult`](cmtremorresult.md) — A result object that contains data about the presence and strength of tremors during a one-minute interval.
- [`CMDyskineticSymptomResult`](cmdyskineticsymptomresult.md) — A result object that contains data about the likely presence of dyskinetic symptoms during a one-minute interval.
