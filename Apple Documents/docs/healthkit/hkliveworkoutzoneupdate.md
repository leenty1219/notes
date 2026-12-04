---
title: "HKLiveWorkoutZoneUpdate"
path: /documentation/healthkit/hkliveworkoutzoneupdate
url: https://developer.apple.com/documentation/healthkit/hkliveworkoutzoneupdate
kind: class
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS, watchOS 27.0+"
---

# HKLiveWorkoutZoneUpdate

*Class*

A structure that contains information about zone transitions during a live workout session.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS, watchOS 27.0+

```swift
class HKLiveWorkoutZoneUpdate
```

## Mentioned in

- [Accessing workout zone data](accessing-workout-zone-data.md)

## Overview

This structure provides details about zone changes as they occur during a workout. The system sends updates to the [`HKLiveWorkoutBuilderDelegate`](hkliveworkoutbuilderdelegate.md) when the person moves between zones.

## Topics

### Accessing update information

- [`lastSampleProcessedDate`](hkliveworkoutzoneupdate/lastsampleprocesseddate.md) — The timestamp of the most recent processed sample at the time of the update.

### Accessing zone data

- [`currentZoneDuration`](hkliveworkoutzoneupdate/currentzoneduration.md) — A property that contains the zone duration just entered.
- [`previousZoneDuration`](hkliveworkoutzoneupdate/previouszoneduration.md) — A property that contains the zone duration that just completed.
- [`zoneGroup`](hkliveworkoutzoneupdate/zonegroup.md) — The zone group that contains the current duration data.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Workout zones

- [Tracking heart rate zones for workouts](tracking-heart-rate-zones-for-workouts.md) — Start a workout on iOS or watchOS and track and display heart rate zones.
- [Accessing workout zone data](accessing-workout-zone-data.md) — Provide training insights to people on your app using workout zone data.
- [`HKWorkoutZone`](hkworkoutzone.md) — A structure that represents a single zone with defined thresholds for a quantity type.
- [`HKWorkoutZoneConfiguration`](hkworkoutzoneconfiguration.md) — A structure that defines a complete set of zones for a quantity type.
- [`HKWorkoutZoneDuration`](hkworkoutzoneduration.md) — A structure that represents the time spent in a specific zone during a workout or activity.
- [`HKWorkoutZoneGroup`](hkworkoutzonegroup.md) — A structure that contains zone configuration and time-in-zone data for a quantity type.
