---
title: "uuid"
path: /documentation/healthkit/hkworkoutactivity/uuid
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity/uuid
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# uuid

*Instance Property*

The activity’s universally unique identifier (UUID).

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var uuid: UUID { get }
```

## Discussion

HealthKit assigns a UUID to the workout activity when you create it. If you want to add your own unique ID, add it to the activity’s [`metadata`](metadata.md) using the [`HKMetadataKeyExternalUUID`](../hkmetadatakeyexternaluuid.md) key.

## See Also

### Accessing workout data

- [`startDate`](startdate.md) — The activitiy’s start date and time.
- [`endDate`](enddate.md) — The activity’s end date and time.
- [`duration`](duration.md) — The activity’s duration, measured in seconds.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the activity.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the activity’s statistics for the provided quantity type.
- [`metadata`](metadata.md) — Metadata that describes the activity.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration information for this part of the workout.
- [`workoutEvents`](workoutevents.md) — An array of events associated with the containing workout and occurring during the activity’s duration.
