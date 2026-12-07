---
title: "predicateForWorkoutActivities(start:end:options:)"
path: /documentation/healthkit/hkquery/predicateforworkoutactivities(start:end:options:)
url: https://developer.apple.com/documentation/healthkit/hkquery/predicateforworkoutactivities(start:end:options:)
kind: method
module: HealthKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+"
---

# predicateForWorkoutActivities(start:end:options:)

*Type Method*

Returns a predicate for workout activities that occur between the start and end date.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+, watchOS 9.0+

```swift
class func predicateForWorkoutActivities(start startDate: Date?, end endDate: Date?, options: HKQueryOptions = []) -> NSPredicate
```

## Parameters

- `startDate`: The start date for the target time interval.
- `endDate`: The end date for the target time interval.
- `options`: A constant that specifies how HealthKit compares the sample’s start and end date with the target time interval. For a list of possible values, see [`HKQueryOptions`](../hkqueryoptions.md).

## Discussion

Use this convenience method to create a predicate that matches workout activities that occur between the specified start and end dates. To use this predicate, call [`predicateForWorkouts(activityPredicate:)`](predicateforworkouts(activitypredicate_)~579e74.md) to wrap this predicate inside a workout predicate. You can then use the workout predicate in your query.

The following sample creates a predicate for workout activities within the last 30 minutes.

```swift
let end = Date()
let start = end.advanced(by: -30.0 * 60.0)

let recentActivityPredicate =
HKQuery.predicateForWorkoutActivities(start: start, end: end)

let workoutPredicate =
HKQuery.predicateForWorkouts(activityPredicate: recentActivityPredicate)
```

## See Also

### Creating workout activity predicates

- [`predicateForWorkoutActivities(workoutActivityType:)`](predicateforworkoutactivities(workoutactivitytype_)~3371c0.md) — Returns a predicate for workout activities based on the type of activity performed.
- [`predicateForWorkoutActivities(operatorType:duration:)`](predicateforworkoutactivities(operatortype_duration_)~9dfac3.md) — Returns a predicate for matching workout activities based on their duration.
- [`predicateForWorkoutActivities(operatorType:quantityType:averageQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_averagequantity_)~90a3c3.md) — Returns a predicate for matching workout activities based the average value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:maximumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_maximumquantity_)~5cb1b3.md) — Returns a predicate for matching workout activities based the maximum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:minimumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_minimumquantity_)~206917.md) — Returns a predicate for matching workout activities based the minimum value of an associated quantity type.
- [`predicateForWorkoutActivities(operatorType:quantityType:sumQuantity:)`](predicateforworkoutactivities(operatortype_quantitytype_sumquantity_)~8dfa3d.md) — Returns a predicate for matching workout activities based the sum of an associated quantity type.
