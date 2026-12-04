---
title: "currentActivity"
path: /documentation/healthkit/hkworkoutsession/currentactivity
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/currentactivity
kind: property
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+"
---

# currentActivity

*Instance Property*

The current workout activity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+

```swift
@NSCopying var currentActivity: HKWorkoutActivity { get }
```

## Discussion

This property contains a workout activity that’s currently in progress (an activity with an [`endDate`](../hkworkoutactivity/enddate.md) property set to `nil`). If you end the activity — for example, by calling [`endCurrentActivity(on:)`](endcurrentactivity(on_)~01ff30.md) or [`updateActivity(uuid:end:completion:)`](../hkworkoutbuilder/updateactivity(uuid_end_completion_)~c445a0.md) — the system sets this property to `nil` until you begin a new activity.

## See Also

### Managing workout activities

- [`beginNewActivity(configuration:date:metadata:)`](beginnewactivity(configuration_date_metadata_)~2c7b1d.md) — Begins a new workout activity in the workout session.
- [`endCurrentActivity(on:)`](endcurrentactivity(on_)~01ff30.md) — Ends the current workout activity.
