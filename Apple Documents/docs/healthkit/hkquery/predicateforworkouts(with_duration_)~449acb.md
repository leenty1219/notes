---
title: "predicateForWorkouts(with:duration:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:duration:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:duration:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForWorkouts(with:duration:)

*Type Method*

Returns a predicate for matching workouts based on their duration.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForWorkouts(with operatorType: NSComparisonPredicate.Operator, duration: TimeInterval) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the duration.
- `duration`: The target duration.

## Return Value

A predicate for matching workouts based on their duration. This predicate works only on workouts.

## Discussion

Use this convenience method to create a predicate that matches against a workout’s duration. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
// Predicate matching workouts equal to or longer than 30 minutes
let workout = HKQuery.predicateForWorkoutsWithOperatorType(
    .GreaterThanOrEqualToPredicateOperatorType,
    duration: 60.0 * 30.0)
 
 
let explicitWorkout = NSPredicate(format: "%K >= %d",
                                  HKPredicateKeyPathWorkoutDuration, 60 * 30)
```

**Objective-C**

```objc
// Predicate matching workouts equal to or longer than 30 minutes
NSPredicate *workout =
    [HKQuery predicateForWorkoutsWithOperatorType:
 
     NSGreaterThanOrEqualToPredicateOperatorType
      duration:60.0 * 30.0];
 
NSPredicate *explicitWorkout =
[NSPredicate predicateWithFormat:@"%K >= %d",
 HKPredicateKeyPathWorkoutDuration,
 60 * 30];
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathWorkoutDuration`](../hkpredicatekeypathworkoutduration.md) — The key path for accessing the workout’s duration.
- [`duration`](../hkworkout/duration.md) — The workout’s duration.

### Creating workout predicates

- [`predicateForObjects(from:)`](predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(with:)`](predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
- [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(operatorType:quantityType:averageQuantity:)`](predicateforworkouts(operatortype_quantitytype_averagequantity_)~9ed375.md) — Returns a predicate for matching workouts based the average value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalDistance:)`](predicateforworkouts(with_totaldistance_)~abcd68.md) — Returns a predicate for matching workouts based on the total distance traveled. *(deprecated)*
- [`predicateForWorkouts(with:totalEnergyBurned:)`](predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
