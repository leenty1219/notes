---
title: "appleMoveTimeGoal"
path: /documentation/healthkit/hkactivitysummary/applemovetimegoal
url: https://developer.apple.com/documentation/healthkit/hkactivitysummary/applemovetimegoal
kind: property
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# appleMoveTimeGoal

*Instance Property*

The user’s daily goal for move time.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
var appleMoveTimeGoal: HKQuantity { get set }
```

## Discussion

The [`HKQuantity`](../hkquantity.md) object for this property must use units of time, such as [`hour()`](../hkunit/hour().md), [`minute()`](../hkunit/minute().md), or [`second()`](../hkunit/second().md). Apple Watch automatically calculates move time based on readings from the watch’s sensors.

## See Also

### Related Documentation

- [`activeEnergyBurned`](../hkquantitytypeidentifier/activeenergyburned.md) — A quantity sample type that measures the amount of active energy the user has burned.

### Accessing the summary’s data

- [`activityMoveMode`](activitymovemode.md) — The move mode that they system used for this activity summary.
- [`HKActivityMoveMode`](../hkactivitymovemode.md) — Constants that specify the value measured by the Move ring on the user’s device.
- [`activeEnergyBurned`](activeenergyburned.md) — The amount of active energy the user burned during the specified day.
- [`activeEnergyBurnedGoal`](activeenergyburnedgoal.md) — The user’s daily goal for active energy burned.
- [`appleMoveTime`](applemovetime.md) — The amount of time the user spent performing activities that involve full-body movements during the specified day.
- [`appleExerciseTime`](appleexercisetime.md) — The amount of time that the user has spent exercising during the specified day.
- [`appleExerciseTimeGoal`](appleexercisetimegoal.md) — The user’s daily exercise goal.
- [`exerciseTimeGoal`](exercisetimegoal.md) — The user’s daily goal for exercise time.
- [`appleStandHours`](applestandhours.md) — The number hours in the specified day during which the user has stood and moved for at least a minute per hour.
- [`standHoursGoal`](standhoursgoal.md) — The user’s daily goal for stand hours.
- [`appleStandHoursGoal`](applestandhoursgoal.md) — The user’s daily goal for stand hours.
- [`HKCategoryValueAppleStandHour`](../hkcategoryvalueapplestandhour.md) — Categories that the system used to indicate whether the user stood during the sample’s duration.
- [`dateComponents(for:)`](datecomponents(for_)~eabb41.md) — Date components that uniquely identify the day represented by the summary object.
