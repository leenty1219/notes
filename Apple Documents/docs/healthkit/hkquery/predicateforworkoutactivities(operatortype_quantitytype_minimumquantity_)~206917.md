---
title: "predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)"
path: /documentation/healthkit/hkquery/predicateforworkoutactivities(operatortype:quantitytype:minimumquantity:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkoutactivities(operatortype:quantitytype:minimumquantity:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)

*Type Method*

Returns a predicate for matching workout activities based the minimum value of an associated quantity type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func predicateForWorkoutActivities(operatorType: NSComparisonPredicate.Operator, quantityType: HKQuantityType, minimumQuantity: HKQuantity) -> NSPredicate
```

## Parameters

- `operatorType`: The operator type to use when comparing the minimum quantity.
- `quantityType`: The type of [`HKQuantitySample`](../hkquantitysample.md) objects used to calculate the minimum quantity.
- `minimumQuantity`: The target value for the minimum quantity.

## Discussion

Use this convenience method to create a predicate that matches workout activities with the specified minimum quantity. To use this predicate, call [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) to wrap this predicate inside a workout predicate. You can then use the workout predicate in your query.

The following sample creates a predicate for workout activities with a minimum heart rate of 150 bmp or higher.

```swift
let quantityType = HKQuantityType(.heartRate)

let expectedQuantity =
HKQuantity(unit: .count().unitDivided(by: .minute()),
           doubleValue: 150.0)

let heartRatePredicate =
HKQuery.predicateForWorkoutActivities(
    operatorType: .greaterThanOrEqualTo,
    quantityType: quantityType,
    minimumQuantity:
        expectedQuantity
)

// Wrap the activity predicate inside a workout predicate.
let workoutPredicate = HKQuery.predicateForWorkouts(activityPredicate: heartRatePredicate)
```

For more information on how HealthKit calculates statistics for [`HKWorkoutActivity`](../hkworkoutactivity.md) objects, see [`statistics(for:)`](../hkworkoutactivity/statistics(for_)~e7f2b2.md).

## See Also

### Creating workout activity predicates

- [`predicateForWorkoutActivities(workoutActivityType:)`](predicateforworkoutactivities(workoutactivitytype_)~3371c0.md) — Returns a predicate for workout activities based on the type of activity performed.
- [`predicateForWorkoutActivities(operatorType:duration:)`](predicateforworkoutactivities(operatortype_duration_)~9dfac3.md) — Returns a predicate for matching workout activities based on their duration.
- [`predicateForWorkoutActivities(start:end:options:)`](predicateforworkoutactivities(start_end_options_)~c7184c.md) — Returns a predicate for workout activities that occur between the start and end date.
- [`predicateForWorkoutActivities(operatorType:quantityType:averageQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_averagequantity_)~90a3c3.md) — Returns a predicate for matching workout activities based the average value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:maximumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_maximumquantity_)~5cb1b3.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:sumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_sumquantity_)~8dfa3d.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
