---
title: "workoutConfiguration"
path: /documentation/healthkit/hkworkoutactivity/workoutconfiguration
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity/workoutconfiguration
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# workoutConfiguration

*Instance Property*

The configuration information for this part of the workout.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var workoutConfiguration: HKWorkoutConfiguration { get }
```

## See Also

### Accessing workout data

- [`uuid`](uuid.md) — The activity’s universally unique identifier (UUID).
- [`startDate`](startdate.md) — The activitiy’s start date and time.
- [`endDate`](enddate.md) — The activity’s end date and time.
- [`duration`](duration.md) — The activity’s duration, measured in seconds.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the activity.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the activity’s statistics for the provided quantity type.
- [`metadata`](metadata.md) — Metadata that describes the activity.
- [`workoutEvents`](workoutevents.md) — An array of events associated with the containing workout and occurring during the activity’s duration.
