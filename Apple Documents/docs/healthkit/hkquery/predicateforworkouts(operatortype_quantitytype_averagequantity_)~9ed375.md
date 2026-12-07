---
title: "predicateForWorkouts(operatorType:quantityType:averageQuantity:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(operatortype:quantitytype:averagequantity:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(operatortype:quantitytype:averagequantity:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# predicateForWorkouts(operatorType:quantityType:averageQuantity:)

*Type Method*

Returns a predicate for matching workouts based the average value of an associated quantity type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func predicateForWorkouts(operatorType: NSComparisonPredicate.Operator, quantityType: HKQuantityType, averageQuantity: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the quantity.
- `quantityType`: The type of [`HKQuantitySample`](../hkquantitysample.md) objects used to calculate the average quantity.
- `averageQuantity`: The target value for the average quantity.

## Discussion

Use this convenience method to create a predicate that matches workouts with the specified average quantity. For more information on how HealthKit calculates statistics for [`HKWorkout`](../hkworkout.md) objects, see [`statistics(for:)`](../hkworkout/statistics(for_)~e7f2b2.md) .

The following sample creates a predicate for workouts with an average heart rate of 150 bmp or higher.

```swift
let quantityType = HKQuantityType(.heartRate)

let expectedQuantity =
HKQuantity(unit: .count().unitDivided(by: .minute()),
           doubleValue: 150.0)

let heartRatePredicate = HKQuery.predicateForWorkouts(
    operatorType: .greaterThanOrEqualTo,
    quantityType: quantityType,
    averageQuantity: expectedQuantity)
```

## See Also

### Creating workout predicates

- [`predicateForObjects(from:)`](predicateforobjects(from_)-5irg9~88b45a.md) — Returns a predicate that matches any objects that have been associated with the provided workout.
- [`predicateForWorkouts(with:)`](predicateforworkouts(with_)~8be1e6.md) — Returns a predicate for matching workouts based on the type of activity.
- [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) — Returns a predicate for matching workouts based on the associated workout activities.
- [`predicateForWorkouts(with:duration:)`](predicateforworkouts(with_duration_)~449acb.md) — Returns a predicate for matching workouts based on their duration.
- [`predicateForWorkouts(operatorType:quantityType:maximumQuantity:)`](predicateforworkouts(operatortype_quantitytype_maximumquantity_)~631348.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:minimumQuantity:)`](predicateforworkouts(operatortype_quantitytype_minimumquantity_)~fe89a3.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkouts(operatorType:quantityType:sumQuantity:)`](predicateforworkouts(operatortype_quantitytype_sumquantity_)~889e5a.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
- [`predicateForWorkouts(with:totalDistance:)`](predicateforworkouts(with_totaldistance_)~abcd68.md) — Returns a predicate for matching workouts based on the total distance traveled. *(deprecated)*
- [`predicateForWorkouts(with:totalEnergyBurned:)`](predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
