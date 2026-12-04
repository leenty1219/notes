---
title: "predicateForWorkouts(with:totalFlightsClimbed:)"
path: /documentation/healthkit/hkquery/predicateforworkouts(with:totalflightsclimbed:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkouts(with:totalflightsclimbed:)
kind: method
module: HealthKit
platforms: "iOS 11.0+ (deprecated 18.0), iPadOS 11.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 4.0+ (deprecated 11.0)"
---

# predicateForWorkouts(with:totalFlightsClimbed:)

*Type Method*

Returns a predicate that matches workout samples based on the number of flights climbed.

**Availability:** iOS 11.0+ (deprecated 18.0), iPadOS 11.0+ (deprecated 18.0), Mac Catalyst 13.0+ (deprecated 18.0), macOS 13.0+ (deprecated 15.0), visionOS 1.0+ (deprecated 2.0), watchOS 4.0+ (deprecated 11.0)

```swift
class func predicateForWorkouts(with operatorType: NSComparisonPredicate.Operator, totalFlightsClimbed: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator to use when comparing the sample to the target number of flights climbed.
- `totalFlightsClimbed`: A quantity representing the target number of flights climbed.

## Return Value

A predicate that matches workouts based on the number of flights climbed.

## Discussion

This convenience method creates a predicate that compares the total flights climbed during a workout with a target number of flights climbed. The following sample uses the convenience method and a predicate format string to create equivalent predicates.

```swift
let flightsClimbed = HKQuantity(unit: HKUnit.count(), doubleValue: 10.0)
let tenFlightsClimbed = HKQuery.predicateForWorkouts(with: .greaterThanOrEqualTo, totalFlightsClimbed: flightsClimbed)

// Creating a predicate using a predicate format string.
let explicitTenFlightsClimbed = NSPredicate(format: "%K >= %@",
                                            HKPredicateKeyPathWorkoutTotalFlightsClimbed,
                                            flightsClimbed)
```

## See Also

### Related Documentation

- [`HKPredicateKeyPathWorkoutTotalFlightsClimbed`](../hkpredicatekeypathworkouttotalflightsclimbed.md) — The key path for accessing the total number of flights of stairs climbed during the workout. *(deprecated)*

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
- [`predicateForWorkouts(with:totalSwimmingStrokeCount:)`](predicateforworkouts(with_totalswimmingstrokecount_)~8be7a9.md) — Returns a predicate that matches workout samples based on the number of strokes while swimming. *(deprecated)*
