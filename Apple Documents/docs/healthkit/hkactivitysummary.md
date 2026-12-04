---
title: "HKActivitySummary"
path: /documentation/healthkit/hkactivitysummary
url: https://developer.apple.com/documentation/healthkit/hkactivitysummary
kind: class
module: HealthKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+"
---

# HKActivitySummary

*Class*

An object that contains the move, exercise, and stand data for a given day.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.2+

```swift
class HKActivitySummary
```

## Mentioned in

- [Executing Activity Summary Queries](executing-activity-summary-queries.md)

## Overview

You can read [`HKActivitySummary`](hkactivitysummary.md) objects from the HealthKit store using an [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) object. Unlike the [`HKSample`](hksample.md) subclasses,  [`HKActivitySummary`](hkactivitysummary.md) instances are mutable, but changes made to the object’s properties have no affect on the values in the HealthKit store.

You can instantiate your own [`HKActivitySummary`](hkactivitysummary.md) objects (if needed), but you can’t save [`HKActivitySummary`](hkactivitysummary.md) objects to the store.

You can display an active summary in iOS using the [`HKActivityRingView`](../healthkitui/hkactivityringview.md) class or in watchOS using the [`WKInterfaceActivityRing`](../watchkit/wkinterfaceactivityring.md) class.

## Topics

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
- [`HKCategoryValueAppleStandHour`](hkcategoryvalueapplestandhour.md) — Categories that the system used to indicate whether the user stood during the sample’s duration.
- [`dateComponents(for:)`](hkactivitysummary/datecomponents(for_)~eabb41.md) — Date components that uniquely identify the day represented by the summary object.

### Specifying predicate key paths

- [`HKPredicateKeyPathDateComponents`](hkpredicatekeypathdatecomponents.md) — The key path for accessing an activity summary’s date components.

### Initializers

- [`init(coder:)`](hkactivitysummary/init(coder_)~4dd5ba.md)

### Instance Properties

- [`isPaused`](hkactivitysummary/ispaused.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Activity rings

- [`HKActivitySummaryQueryDescriptor`](hkactivitysummaryquerydescriptor.md) — A query interface that reads activity summaries using Swift concurrency.
- [`HKActivitySummaryQuery`](hkactivitysummaryquery.md) — A query for reading activity summary objects from the HealthKit store.
- [`HKActivityRingView`](../healthkitui/hkactivityringview.md) — A view that uses the Move, Exercise, and Stand activity rings to display data from a HealthKit activity summary object.
- [`HKActivityMoveModeObject`](hkactivitymovemodeobject.md) — An object that contains a movement mode value.
