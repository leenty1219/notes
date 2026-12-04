---
title: "HKCategoryValueAppleStandHour"
path: /documentation/healthkit/hkcategoryvalueapplestandhour
url: https://developer.apple.com/documentation/healthkit/hkcategoryvalueapplestandhour
kind: enum
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKCategoryValueAppleStandHour

*Enumeration*

Categories that the system used to indicate whether the user stood during the sample’s duration.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum HKCategoryValueAppleStandHour
```

## Topics

### Constants

- [`HKCategoryValueAppleStandHour.stood`](hkcategoryvalueapplestandhour/stood.md) — The user stood up and moved for at least one continuous minute during the sample.
- [`HKCategoryValueAppleStandHour.idle`](hkcategoryvalueapplestandhour/idle.md) — The user didn’t stand up and move for at least one continuous minute during the sample.

### Initializers

- [`init(rawValue:)`](hkcategoryvalueapplestandhour/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HKCategoryValuePredicateProviding`](hkcategoryvaluepredicateproviding.md) — A protocol for objects that produce predicates that match category value samples.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the summary’s data

- [`activityMoveMode`](hkactivitysummary/activitymovemode.md) — The move mode that they system used for this activity summary.
- [`HKActivityMoveMode`](hkactivitymovemode.md) — Constants that specify the value measured by the Move ring on the user’s device.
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
- [`dateComponents(for:)`](hkactivitysummary/datecomponents(for_)~eabb41.md) — Date components that uniquely identify the day represented by the summary object.
