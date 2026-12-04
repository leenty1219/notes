---
title: "predicateForWorkouts(with:totalEnergyBurned:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:totalenergyburned:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:totalenergyburned:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)"
---

# predicateForWorkouts(with:totalEnergyBurned:)

*Type Method*

Returns a predicate for matching workouts based on the total energy burned.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 2.0+ (deprecated 11.0)

```swift
class func predicateForWorkouts(with operatorType: NSComparisonPredicate.Operator, totalEnergyBurned: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the total energy burned.
- `totalEnergyBurned`: The target amount of energy burned.

## Return Value

A predicate for matching workouts based on the total energy burned. This predicate works only on workouts.

## Discussion

Use this convenience method to create a predicate that matches against a workout’s total energy burned. The following sample uses both the convenience method and a predicate format string to create equivalent predicates.

**Swift**

```swift
// Predicate matching workouts burning 500 calories or more
let energyBurned = HKQuantity(unit: HKUnit.kilocalorieUnit(), doubleValue: 500)
let workout = HKQuery.predicateForWorkoutsWithOperatorType(
    .GreaterThanOrEqualToPredicateOperatorType,
    totalEnergyBurned: energyBurned)
 
 
let explicitWorkout = NSPredicate(format: "%K >= %@",
                                  HKPredicateKeyPathWorkoutTotalEnergyBurned, energyBurned)
```

**Objective-C**

```objc
// Predicate matching workouts burning 500 calories or more
HKQuantity *energyBurned =
[HKQuantity quantityWithUnit:[HKUnit kilocalorieUnit] doubleValue:500];
 
NSPredicate *workout =
    [HKQuery predicateForWorkoutsWithOperatorType:
     NSGreaterThanOrEqualToPredicateOperatorType
     totalEnergyBurned:energyBurned];
 
NSPredicate *explicitWorkout =
[NSPredicate predicateWithFormat:@"%K >= %@",
 HKPredicateKeyPathWorkoutTotalEnergyBurned,
 energyBurned];
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathWorkoutTotalEnergyBurned`](../hkpredicatekeypathworkouttotalenergyburned.md) — The key path for accessing the workout’s total energy burned. *(deprecated)*
- [`totalEnergyBurned`](../hkworkout/totalenergyburned.md) — The total active energy burned during the workout. *(deprecated)*

### Creating workout predicates

- [`predicateForObjects(from:)`](predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(with:)`](predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
- [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(with:duration:)`](predicateforworkouts(with_duration_)~449acb.md) — Returns a predicate for matching workouts based on their duration.
- [`predicateForWorkouts(operatorType:quantityType:averageQuantity:)`](predicateforworkouts(operatortype_quantitytype_averagequantity_)~9ed375.md) — Returns a predicate for matching workouts based the average value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalDistance:)`](predicateforworkouts(with_totaldistance_)~abcd68.md) — Returns a predicate for matching workouts based on the total distance traveled. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
