---
title: "predicateForWorkoutActivities(workoutActivityType:)"
path: /documentation/healthkit/hkquery/predicateforworkoutactivities(workoutactivitytype:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkoutactivities(workoutactivitytype:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# predicateForWorkoutActivities(workoutActivityType:)

*Type Method*

Returns a predicate for workout activities based on the type of activity performed.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func predicateForWorkoutActivities(workoutActivityType: HKWorkoutActivityType) -> NSPredicate
```

## Parameters

- `workoutActivityType`: The type of activity. For a list of valid workout activities, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).

## Mentioned in

- [Dividing a HealthKit workout into activities](../dividing-a-healthkit-workout-into-activities.md)

## Discussion

To use this predicate, call [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) to wrap this predicate inside a workout predicate. You can then use the workout predicate in your query.

The following example creates a predicate that matches workout activities with a [`HKWorkoutActivityType.running`](../hkworkoutactivitytype/running.md) type.

```swift
let runningActivityPredicate =
HKQuery.predicateForWorkoutActivities(workoutActivityType: .running)

let workoutPredicate =
HKQuery.predicateForWorkouts(activityPredicate: runningActivityPredicate)
```

## See Also

### Creating workout activity predicates

- [`predicateForWorkoutActivities(operatorType:duration:)`](predicateforworkoutactivities(operatortype_duration_)~9dfac3.md) — Returns a predicate for matching workout activities based on their duration.
- [`predicateForWorkoutActivities(start:end:options:)`](predicateforworkoutactivities(start_end_options_)~c7184c.md) — Returns a predicate for workout activities that occur between the start and end date.
- [`predicateForWorkoutActivities(operatorType:quantityType:averageQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_averagequantity_)~90a3c3.md) — Returns a predicate for matching workout activities based the average value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:maximumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_maximumquantity_)~5cb1b3.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_minimumquantity_)~206917.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:sumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_sumquantity_)~8dfa3d.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
