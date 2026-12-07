---
title: "discardWorkout()"
path: /documentation/healthkit/hkworkoutbuilder/discardworkout()
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/discardworkout()
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# discardWorkout()

*Instance Method*

Stops the collection of data and discards the current results without saving the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func discardWorkout()
```

## See Also

### Ending the workout

- [`endCollection(withEnd:completion:)`](endcollection(withend_completion_)~2132de.md) — Stops the collection of data, sets the workout’s end date, and deactivates the workout builder.
- [`endDate`](enddate.md) — The workout’s end date and time.
- [`finishWorkout(completion:)`](finishworkout(completion_)~74646c.md) — Creates the workout, using the samples and events added to the builder, and saves it to the HealthKit store.
