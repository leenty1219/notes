---
title: "HKActivityMoveMode"
path: /documentation/healthkit/hkactivitymovemode
url: https://developer.apple.com/documentation/healthkit/hkactivitymovemode
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKActivityMoveMode

*Enumeration*

Constants that specify the value measured by the Move ring on the user’s device.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum HKActivityMoveMode
```

## Overview

For younger users, HealthKit’s activity summary can track move time instead of active energy burned:

- HealthKit encourages users under 13 years old to track move time.
- Users 13 to 18 years old can choose to track move time or active energy burned.
- All users over 18 years old track active energy burned.

## Topics

### Move Modes

- [`HKActivityMoveMode.activeEnergy`](hkactivitymovemode/activeenergy.md) — A value that indicates the Move ring measures active energy burned.
- [`HKActivityMoveMode.appleMoveTime`](hkactivitymovemode/applemovetime.md) — A value that indicates the Activity app’s Move ring measures Apple Move Time.

### Initializers

- [`init(rawValue:)`](hkactivitymovemode/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the summary’s data

- [`activityMoveMode`](hkactivitysummary/activitymovemode.md) — The move mode that they system used for this activity summary.
- [`activeEnergyBurned`](hkactivitysummary/activeenergyburned.md) — The amount of active energy the user burned during the specified day.
- [`activeEnergyBurnedGoal`](hkactivitysummary/activeenergyburnedgoal.md) — The user’s daily goal for active energy burned.
- [`appleMoveTime`](hkactivitysummary/applemovetime.md) — The amount of time the user spent performing activities that involve full-body movements during the specified day.
- [`appleMoveTimeGoal`](hkactivitysummary/applemovetimegoal.md) — The user’s daily goal for move time.
- [`appleExerciseTime`](hkactivitysummary/appleexercisetime.md) — The amount of time that the user has spent exercising during the specified day.
- [`appleExerciseTimeGoal`](hkactivitysummary/appleexercisetimegoal.md) — The user’s daily exercise goal.
- [`exerciseTimeGoal`](hkactivitysummary/exercisetimegoal.md) — The user’s daily goal for exercise time.
- [`appleStandHours`](hkactivitysummary/applestandhours.md) — The number hours in the specified day during which the user has stood and moved for at least a minute per hour.
- [`standHoursGoal`](hkactivitysummary/standhoursgoal.md) — The user’s daily goal for stand hours.
- [`appleStandHoursGoal`](hkactivitysummary/applestandhoursgoal.md) — The user’s daily goal for stand hours.
- [`HKCategoryValueAppleStandHour`](hkcategoryvalueapplestandhour.md) — Categories that the system used to indicate whether the user stood during the sample’s duration.
- [`dateComponents(for:)`](hkactivitysummary/datecomponents(for_)~eabb41.md) — Date components that uniquely identify the day represented by the summary object.
