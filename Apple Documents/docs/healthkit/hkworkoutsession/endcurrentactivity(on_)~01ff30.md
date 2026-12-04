---
title: "endCurrentActivity(on:)"
path: /documentation/healthkit/hkworkoutsession/endcurrentactivity(on:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/endcurrentactivity(on:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+"
---

# endCurrentActivity(on:)

*Instance Method*

Ends the current workout activity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+

```swift
func endCurrentActivity(on date: Date)
```

## Parameters

- `date`: The end date and time for the activity.

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## Discussion

This method asynchronously ends the current activity. HealthKit calls the session delegate’s [`workoutSession(_:didEndActivityWith:date:)`](../hkworkoutsessiondelegate/workoutsession(__didendactivitywith_date_)~2b3ba1.md) method after the activity ends. HealthKit stops collecting data related to this activity.

## See Also

### Managing workout activities

- [`currentActivity`](currentactivity.md) — The current workout activity.
- [`beginNewActivity(configuration:date:metadata:)`](beginnewactivity(configuration_date_metadata_)~2c7b1d.md) — Begins a new workout activity in the workout session.
