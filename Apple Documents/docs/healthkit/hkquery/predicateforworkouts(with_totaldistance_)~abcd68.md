---
title: "predicateForWorkouts(with:totalDistance:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:totaldistance:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:totaldistance:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# predicateForWorkouts(with:totalDistance:)

*Type Method*

Returns a predicate for matching workouts based on the total distance traveled.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func predicateForWorkouts(with operatorType: NSComparisonPredicate.Operator, totalDistance: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the total distance.
- `totalDistance`: The target distance.

## Return Value

A predicate for matching workouts based on the total distance traveled. This predicate works only on workouts.

## Discussion

Use this convenience method to create a predicate that matches against a workout’s total distance. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
// Predicate matching workouts covering 6.5 miles or more.
let distance = HKQuantity(unit: HKUnit.mileUnit(), doubleValue: 6.5)
let workout = HKQuery.predicateForWorkoutsWithOperatorType(
    .GreaterThanOrEqualToPredicateOperatorType,
    totalDistance: distance)
 
 
let explicitWorkout = NSPredicate(format: "%K >= %@",
                                  HKPredicateKeyPathWorkoutTotalDistance, distance)
```

**Objective-C**

```objc
// Predicate matching workouts covering 6.5 miles or more.
HKQuantity *distance =
    [HKQuantity quantityWithUnit:[HKUnit mileUnit] doubleValue:6.5];
 
NSPredicate *workout =
    [HKQuery predicateForWorkoutsWithOperatorType:
     NSGreaterThanOrEqualToPredicateOperatorType
     totalDistance:distance];
 
NSPredicate *explicitWorkout =
[NSPredicate predicateWithFormat:@"%K >= %@",
 HKPredicateKeyPathWorkoutTotalDistance,
 distance];
```

## See Also

### Related Documentation

- [`totalDistance`](../hkworkout/totaldistance.md) — The total distance traveled during the workout. *(deprecated)*
- [`HKPredicateKeyPathWorkoutTotalDistance`](../hkpredicatekeypathworkouttotaldistance.md) — The key path for accessing the workout’s total distance. *(deprecated)*

### Creating workout predicates

- [`predicateForObjects(from:)`](predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(with:)`](predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
- [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(with:duration:)`](predicateforworkouts(with_duration_)~449acb.md) — Returns a predicate for matching workouts based on their duration.
- [`predicateForWorkouts(operatorType:quantityType:averageQuantity:)`](predicateforworkouts(operatortype_quantitytype_averagequantity_)~9ed375.md) — Returns a predicate for matching workouts based the average value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalEnergyBurned:)`](predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
