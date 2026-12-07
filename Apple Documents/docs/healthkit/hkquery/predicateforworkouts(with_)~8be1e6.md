---
title: "predicateForWorkouts(with:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:)
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForWorkouts(with:)

*Type Method*

Returns a predicate for matching workouts based on the type of activity.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForWorkouts(with workoutActivityType: HKWorkoutActivityType) -> NSPredicate
```

## Parameters

- `workoutActivityType`: The type of activity. For a list of valid workout activities, see [`HKWorkoutActivityType`](../hkworkoutactivitytype.md).

## Return Value

A predicate for matching workouts based on the type of activity.

## Discussion

Use this convenience method to create a predicate that matches workouts based on their activity. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let workout = HKQuery.predicateForWorkouts(with: .curling)
 
 
let explicitWorkout = NSPredicate(format: "%K == %d",
                                  HKPredicateKeyPathWorkoutType,
                                  HKWorkoutActivityType.curling.rawValue)
```

**Objective-C**

```objc
NSPredicate *workout =
    [HKQuery predicateForWorkoutsWithWorkoutActivityType:
     HKWorkoutActivityTypeCurling];
 
NSPredicate *explicitWorkout =
[NSPredicate predicateWithFormat:@"%K == %d",
 HKPredicateKeyPathWorkoutType,
 HKWorkoutActivityTypeCurling];
```

## See Also

### Related Documentation

- [`workoutActivityType`](../hkworkout/workoutactivitytype.md) — The type of activity performed during the workout.
- [`HKPredicateKeyPathWorkoutType`](../hkpredicatekeypathworkouttype.md) — The key path for accessing the workout’s type.

### Creating workout predicates

- [`predicateForObjects(from:)`](predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(with:duration:)`](predicateforworkouts(with_duration_)~449acb.md) — Returns a predicate for matching workouts based on their duration.
- [`predicateForWorkouts(operatorType:quantityType:averageQuantity:)`](predicateforworkouts(operatortype_quantitytype_averagequantity_)~9ed375.md) — Returns a predicate for matching workouts based the average value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalDistance:)`](predicateforworkouts(with_totaldistance_)~abcd68.md) — Returns a predicate for matching workouts based on the total distance traveled. *(deprecated)*
- [`predicateForWorkouts(with:totalEnergyBurned:)`](predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
