---
title: "init(route:dataHandler:)"
path: /documentation/healthkit/hkworkoutroutequery/init(route:datahandler:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutroutequery/init(route:datahandler:)
kind: init
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# init(route:dataHandler:)

*Initializer*

Creates a new query to access the location data associated with a workout route.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
init(route workoutRoute: HKWorkoutRoute, dataHandler: @escaping @Sendable (HKWorkoutRouteQuery, [CLLocation]?, Bool, (any Error)?) -> Void)
```

## Parameters

- `workoutRoute`: The workout route containing the location data.
- `dataHandler`: A block called each time the system returns a batch of location data. This block may be called one or more times.

  The block is passed the following parameters:

  - **`query`**: The query that returns the location data.
- **`routeData`**: A batch of location data, or `nil` if an error has occurred.
- **`done`**: A Boolean value that indicates whether the query is complete. It is [`true`](../../swift/true.md) if all the location data has been returned. If one or more additional batches of data are still pending, it is [`false`](../../swift/false.md).
- **`error`**: An object that describes the error, if an error has occurred; otherwise, `nil`.

## Return Value

A newly initialized route query.

## See Also

### Creating route queries

- [`init(route:dateInterval:dataHandler:)`](init(route_dateinterval_datahandler_)~dabce3.md) — Creates a new query to access the location data associated with a workout route during the specified date interval.
