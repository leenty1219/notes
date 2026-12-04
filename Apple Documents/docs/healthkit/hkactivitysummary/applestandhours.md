---
title: "appleStandHours"
path: /documentation/healthkit/hkactivitysummary/applestandhours
url: https://developer.apple.com/documentation/healthkit/hkactivitysummary/applestandhours
kind: property
module: HealthKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+"
---

# appleStandHours

*Instance Property*

The number hours in the specified day during which the user has stood and moved for at least a minute per hour.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+

```swift
var appleStandHours: HKQuantity { get set }
```

## Discussion

The [`HKQuantity`](../hkquantity.md) object for this property must use [`count()`](../hkunit/count().md) units.

## See Also

### Related Documentation

- [`appleStandHour`](../hkcategorytypeidentifier/applestandhour.md) — A category sample type that counts the number of hours in the day during which the user has stood and moved for at least one minute per hour.

### Accessing the summary’s data

- [`activityMoveMode`](activitymovemode.md) — The move mode that they system used for this activity summary.
- [`HKActivityMoveMode`](../hkactivitymovemode.md) — Constants that specify the value measured by the Move ring on the user’s device.
- [`activeEnergyBurned`](activeenergyburned.md) — The amount of active energy the user burned during the specified day.
- [`activeEnergyBurnedGoal`](activeenergyburnedgoal.md) — The user’s daily goal for active energy burned.
- [`appleMoveTime`](applemovetime.md) — The amount of time the user spent performing activities that involve full-body movements during the specified day.
- [`appleMoveTimeGoal`](applemovetimegoal.md) — The user’s daily goal for move time.
- [`appleExerciseTime`](appleexercisetime.md) — The amount of time that the user has spent exercising during the specified day.
- [`appleExerciseTimeGoal`](appleexercisetimegoal.md) — The user’s daily exercise goal.
- [`exerciseTimeGoal`](exercisetimegoal.md) — The user’s daily goal for exercise time.
- [`standHoursGoal`](standhoursgoal.md) — The user’s daily goal for stand hours.
- [`appleStandHoursGoal`](applestandhoursgoal.md) — The user’s daily goal for stand hours.
- [`HKCategoryValueAppleStandHour`](../hkcategoryvalueapplestandhour.md) — Categories that the system used to indicate whether the user stood during the sample’s duration.
- [`dateComponents(for:)`](datecomponents(for_)~eabb41.md) — Date components that uniquely identify the day represented by the summary object.
