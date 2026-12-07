---
title: "endDate"
path: /documentation/healthkit/hkworkoutbuilder/enddate
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/enddate
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# endDate

*Instance Property*

The workout’s end date and time.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
var endDate: Date? { get }
```

## See Also

### Ending the workout

- [`endCollection(withEnd:completion:)`](endcollection(withend_completion_)~2132de.md) — Stops the collection of data, sets the workout’s end date, and deactivates the workout builder.
- [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) — Creates the workout, using the samples and events added to the builder, and saves it to the HealthKit store.
- [`discardWorkout()`](discardworkout().md) — Stops the collection of data and discards the current results without saving the workout.
