---
title: "CMTremorResult"
path: /documentation/coremotion/cmtremorresult
url: https://developer.apple.com/documentation/coremotion/cmtremorresult
kind: class
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+"
---

# CMTremorResult

*Class*

A result object that contains data about the presence and strength of tremors during a one-minute interval.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 5.0+

```swift
class CMTremorResult
```

## Mentioned in

- [Getting movement disorder symptom data](getting-movement-disorder-symptom-data.md)

## Overview

The following equation is always true: [`percentUnknown`](cmtremorresult/percentunknown.md) `+` [`percentNone`](cmtremorresult/percentnone.md) `+` [`percentSlight`](cmtremorresult/percentslight.md) `+` [`percentMild`](cmtremorresult/percentmild.md) `+` [`percentModerate`](cmtremorresult/percentmoderate.md) `+` [`percentStrong`](cmtremorresult/percentstrong.md) `= 1.0`.

## Topics

### Reading the Time Interval

- [`startDate`](cmtremorresult/startdate.md) — The result’s start time and date.
- [`endDate`](cmtremorresult/enddate.md) — The result’s end time and date.

### Accessing Tremor Data

- [`percentUnknown`](cmtremorresult/percentunknown.md) — The percentage of time when the algorithm couldn’t make a determination.
- [`percentNone`](cmtremorresult/percentnone.md) — The percentage of time when no tremor was detected.
- [`percentSlight`](cmtremorresult/percentslight.md) — The percentage of time when a tremor was likely, and the displacement amplitude was slight.
- [`percentMild`](cmtremorresult/percentmild.md) — The percentage of time when a tremor was likely, and the displacement amplitude was mild.
- [`percentModerate`](cmtremorresult/percentmoderate.md) — The percentage of time when a tremor was likely, and the displacement amplitude was moderate.
- [`percentStrong`](cmtremorresult/percentstrong.md) — The percentage of time when a tremor was likely, and the displacement amplitude was strong.

### Initializers

- [`init(coder:)`](cmtremorresult/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

## See Also

### Movement disorder

- [Getting movement disorder symptom data](getting-movement-disorder-symptom-data.md) — Retrieve data from the Apple Watch’s movement disorder manager.
- [Adhering to the movement disorder data collection requirements](adhering-to-the-movement-disorder-data-collection-requirements.md) — Ensure that your users understand and have control over the data your app collects.
- [Movement disorder algorithm changelog](movement-disorder-algorithm-changelog.md) — A chronological log of notable changes to the movement disorder algorithm.
- [`CMMovementDisorderManager`](cmmovementdisordermanager.md) — A manager for recording and querying movement disorder data.
- [`CMDyskineticSymptomResult`](cmdyskineticsymptomresult.md) — A result object that contains data about the likely presence of dyskinetic symptoms during a one-minute interval.
