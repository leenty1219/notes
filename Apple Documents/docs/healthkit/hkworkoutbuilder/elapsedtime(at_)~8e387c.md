---
title: "elapsedTime(at:)"
path: /documentation/healthkit/hkworkoutbuilder/elapsedtime(at:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/elapsedtime(at:)
kind: method
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# elapsedTime(at:)

*Instance Method*

Calculates the duration of the workout at the specified time.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
func elapsedTime(at date: Date) -> TimeInterval
```

## Parameters

- `date`: The end date to use to calculate the duration.

## Discussion

The duration of a workout doesn’t include intervals between pause and resume events.

> **Note**
>
>  The duration of a workout can decrease when you add past occurrences of pause events.

## See Also

### Starting the workout

- [`beginCollection(withStart:completion:)`](begincollection(withstart_completion_)~20cc9c.md) — Sets the workout’s start date and begins building the workout.
- [`startDate`](startdate.md) — The workout’s start date and time.
