---
title: "predicateForWorkouts(with:totalSwimmingStrokeCount:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:totalswimmingstrokecount:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:totalswimmingstrokecount:)
kind: method
module: HealthKit
platforms: "iOS 10.0+ (deprecated 18.0), iPadOS 10.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 3.0+ (deprecated 11.0)"
---

# predicateForWorkouts(with:totalSwimmingStrokeCount:)

*Type Method*

Returns a predicate that matches workout samples based on the number of strokes while swimming.

**Availability:** iOS 10.0+ (deprecated 18.0), iPadOS 10.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 3.0+ (deprecated 11.0)

```swift
class func predicateForWorkouts(with operatorType: NSComparisonPredicate.Operator, totalSwimmingStrokeCount: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator to use when comparing the sample to the target number of flights climbed.
- `totalSwimmingStrokeCount`: A quantity representing the target stroke count.

## Return Value

A predicate that matches workouts based on the number of strokes while swimming.

## Discussion

This convenience method creates a predicate that compares the number of swimming strokes during a workout with a target number. The following sample uses the convenience method and a predicate format string to create equivalent predicates.

```swift
// Creating a predicate using the convenience method.
let swimmingStrokeCount = HKQuantity(unit: HKUnit.count(), doubleValue: 500.0)
let longSwim = HKQuery.predicateForWorkouts(with: .greaterThanOrEqualTo, totalSwimmingStrokeCount: swimmingStrokeCount)

// Creating a predicate using a predicate format string.
let explicitLongSwim = NSPredicate(format: "%K >= %@",
                                   HKPredicateKeyPathWorkoutTotalSwimmingStrokeCount,
                                   swimmingStrokeCount)
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathWorkoutTotalSwimmingStrokeCount`](../hkpredicatekeypathworkouttotalswimmingstrokecount.md) — The key path for accessing the number of strokes during a swimming workout. *(deprecated)*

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
- [`predicateForWorkouts(with:totalEnergyBurned:)`](predicateforworkouts(with_totalenergyburned_)~c35a54.md) — Returns a predicate for matching workouts based on the total energy burned. *(deprecated)*
- [`predicateForWorkouts(with:totalFlightsClimbed:)`](predicateforworkouts(with_totalflightsclimbed_)~deefcf.md) — Returns a predicate that matches workout samples based on the number of flights climbed. *(deprecated)*
