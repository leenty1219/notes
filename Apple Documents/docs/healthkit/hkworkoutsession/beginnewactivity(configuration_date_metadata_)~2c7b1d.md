---
title: "beginNewActivity(configuration:date:metadata:)"
path: /documentation/healthkit/hkworkoutsession/beginnewactivity(configuration:date:metadata:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutsession/beginnewactivity(configuration:date:metadata:)
kind: method
module: HealthKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+"
---

# beginNewActivity(configuration:date:metadata:)

*Instance Method*

Begins a new workout activity in the workout session.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS, visionOS 1.0+, watchOS 9.0+

```swift
func beginNewActivity(configuration workoutConfiguration: HKWorkoutConfiguration, date: Date, metadata: [String : Any]?)
```

## Parameters

- `workoutConfiguration`: The configuration information for the activity. For [`HKWorkoutActivityType.swimBikeRun`](../hkworkoutactivitytype/swimbikerun.md) workouts, the activity’s configuration must use the [`HKWorkoutActivityType.swimming`](../hkworkoutactivitytype/swimming.md), [`HKWorkoutActivityType.cycling`](../hkworkoutactivitytype/cycling.md), or [`HKWorkoutActivityType.running`](../hkworkoutactivitytype/running.md) activity types. For interval training, the activity’s configuration must use the same activity type as the containing workout.
- `date`: The activity’s start date and time.
- `metadata`: Metadata that provides additional information about the activity.

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## Discussion

This method asynchronously creates a new workout activity. HealthKit calls the session delegate’s [`workoutSession(_:didBeginActivityWith:date:)`](../hkworkoutsessiondelegate/workoutsession(__didbeginactivitywith_date_)~483181.md) method after the activity begins. If the workout already has a current activity, HealthKit also ends that activity.

HealthKit may also set the data source’s [`typesToCollect`](../hkliveworkoutdatasource/typestocollect.md) value based on the new activity. If you’ve never modified the types that the data source collects (for example, by calling [`enableCollection(for:predicate:)`](../hkliveworkoutdatasource/enablecollection(for_predicate_)~e82302.md) or [`disableCollection(for:)`](../hkliveworkoutdatasource/disablecollection(for_)~049981.md)), HealthKit automatically sets the [`typesToCollect`](../hkliveworkoutdatasource/typestocollect.md) property to a set of relevant data types based on the new actiity. However, if you’ve explicitly set the collected data types, HealthKit won’t modify them; therefore, you may need to update them for the new activity.

## See Also

### Managing workout activities

- [`currentActivity`](currentactivity.md) — The current workout activity.
- [`endCurrentActivity(on:)`](endcurrentactivity(on_)~01ff30.md) — Ends the current workout activity.
