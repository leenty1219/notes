---
title: "seriesType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/seriestype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/seriestype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# seriesType(forIdentifier:)

*Type Method*

Returns the shared series type for the provided identifier.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func seriesType(forIdentifier identifier: String) -> HKSeriesType?
```

## Parameters

- `identifier`: A series type identifier. In iOS 11 and watchOS 4, there is only one series type identifier: [`HKWorkoutRouteTypeIdentifier`](../hkworkoutroutetypeidentifier.md).

## Return Value

The shared [`HKSeriesType`](../hkseriestype.md) instance based on the provided identifier.

## Discussion

This method returns an instance of the [`HKSeriesType`](../hkseriestype.md) concrete subclass. HealthKit uses series types to represent samples that store a series of items. You can’t directly instantiate these samples; instead, use a [`HKSeriesBuilder`](../hkseriesbuilder.md) subclass to create them. Use series types to ask  for permission to read series data from the HealthKit store.

## See Also

### Related Documentation

- [`workoutRoute()`](../hkseriestype/workoutroute().md) — Returns a series type object for workout routes.
- [`HKWorkoutRoute`](../hkworkoutroute.md) — A sample that contains a workout’s route data.
- [`HKWorkoutRouteBuilder`](../hkworkoutroutebuilder.md) — A builder object that incrementally constructs a workout route.
