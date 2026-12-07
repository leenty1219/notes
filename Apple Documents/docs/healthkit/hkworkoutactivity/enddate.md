---
title: "endDate"
path: /documentation/healthkit/hkworkoutactivity/enddate
url: https://developer.apple.com/documentation/healthkit/hkworkoutactivity/enddate
kind: property
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# endDate

*Instance Property*

The activity’s end date and time.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
var endDate: Date? { get }
```

## Discussion

While a workout activity is in progress, this value is `nil`. When set to a non-`nil` value, the end date must be equal to or later than its start date.

## See Also

### Accessing workout data

- [`uuid`](uuid.md) — The activity’s universally unique identifier (UUID).
- [`startDate`](startdate.md) — The activitiy’s start date and time.
- [`duration`](duration.md) — The activity’s duration, measured in seconds.
- [`allStatistics`](allstatistics.md) — A dictionary that contains all the statistics for the activity.
- [`statistics(for:)`](statistics(for_)~e7f2b2.md) — Returns the activity’s statistics for the provided quantity type.
- [`metadata`](metadata.md) — Metadata that describes the activity.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration information for this part of the workout.
- [`workoutEvents`](workoutevents.md) — An array of events associated with the containing workout and occurring during the activity’s duration.
