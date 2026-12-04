---
title: "predicateForWorkoutActivities(operatorType:duration:)"
path: /documentation/healthkit/hkquery/predicateforworkoutactivities(operatortype:duration:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkoutactivities(operatortype:duration:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# predicateForWorkoutActivities(operatorType:duration:)

*Type Method*

Returns a predicate for matching workout activities based on their duration.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func predicateForWorkoutActivities(operatorType: NSComparisonPredicate.Operator, duration: TimeInterval) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the duration.
- `duration`: The target duration.

## Return Value

A predicate for matching workout activities based on their duration. This predicate works only on workout activities.

## Discussion

Use this convenience method to create a predicate that matches against an activity’s duration. To use this predicate, call [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) to wrap this predicate inside a workout predicate. You can then use the workout predicate in your query.

The following sample creates a predicate for matching workout activities with a duration of 30 minutes or longer.

```swift
let longWorkoutActivityPredicate = HKQuery.predicateForWorkoutActivities(operatorType: .greaterThanOrEqualTo, duration: 60.0 * 30.0)


// Wrap the activity predicate inside a workout predicate.
let workoutPredicate = HKQuery.predicateForWorkouts(activityPredicate: longWorkoutActivityPredicate)
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathWorkoutDuration`](../hkpredicatekeypathworkoutduration.md) — The key path for accessing the workout’s duration.
- [`duration`](../hkworkout/duration.md) — The workout’s duration.

### Creating workout activity predicates

- [`predicateForWorkoutActivities(workoutActivityType:)`](predicateforworkoutactivities(workoutactivitytype_)~3371c0.md) — Returns a predicate for workout activities based on the type of activity performed.
- [`predicateForWorkoutActivities(start:end:options:)`](predicateforworkoutactivities(start_end_options_)~c7184c.md) — Returns a predicate for workout activities that occur between the start and end date.
- [`predicateForWorkoutActivities(operatorType:quantityType:averageQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_averagequantity_)~90a3c3.md) — Returns a predicate for matching workout activities based the average value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:maximumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_maximumquantity_)~5cb1b3.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_minimumquantity_)~206917.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:sumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_sumquantity_)~8dfa3d.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
