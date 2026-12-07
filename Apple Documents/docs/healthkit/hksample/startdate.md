---
title: "startDate"
path: /documentation/healthkit/hksample/startdate
url: https://developer.apple.com/documentation/healthkit/hksample/startdate
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# startDate

*Instance Property*

The sample’s start date.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var startDate: Date { get }
```

## Mentioned in

- [Adding samples to a workout](../adding-samples-to-a-workout.md)
- [Running workout sessions](../running-workout-sessions.md)

## Discussion

The sample’s start date must be equal to or earlier than its end date.

Some samples—for example, body temperature—represent a single point in time. For these samples, both the start and the end date are the same, because they both refer to the point in time when the sample was taken.

Other samples—for example, step count—represent data over a time interval. Here, the sample should use different start and end dates. These dates mark the beginning and end of the sample’s time interval, respectively.

## See Also

### Accessing the Sample’s Data

- [`endDate`](enddate.md) — The sample’s end date.
- [`hasUndeterminedDuration`](hasundeterminedduration.md) — Indicates whether the sample has an unknown duration.
- [`sampleType`](sampletype.md) — The sample type.
