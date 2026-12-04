---
title: "predicateForObjects(from:)"
path: /documentation/healthkit/hkquery/predicateforobjects(from:)-5irg9
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforobjects(from:)-5irg9
kind: method
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# predicateForObjects(from:)

*Type Method*

Returns a predicate that matches any objects that have been associated with the provided workout.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
class func predicateForObjects(from workout: HKWorkout) -> NSPredicate
```

## Parameters

- `workout`: The workout you are searching for.

## Return Value

A predicate that matches any objects that have been added to the provided workout.

## Mentioned in

- [Adding samples to a workout](../adding-samples-to-a-workout.md)

## Discussion

Use this convenience method to create a predicate that matches all the HealthKit objects for a given workout. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
let workoutObjects = HKQuery.predicateForObjectsFromWorkout(workout)
 
let explicitWorkoutObjects =
    NSPredicate(format: "%K == %@", HKPredicateKeyPathWorkout, workout)
```

**Objective-C**

```objc
NSPredicate *workoutObjects = [HKQuery predicateForObjectsFromWorkout:workout];
 
NSPredicate *explicitWorkoutObjects =
[NSPredicate predicateWithFormat:@"%K == %@",
 HKPredicateKeyPathWorkout,
 workout];
```

## See Also

### Related Documentation

- [`add(_:to:completion:)`](../hkhealthstore/add(__to_completion_)~14943b.md) — Associates the provided samples with the specified workout. *(deprecated)*

### Creating workout predicates

- [`predicateForWorkouts(with:)`](predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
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
