---
title: "insertRouteData(_:completion:)"
path: /documentation/healthkit/hkworkoutroutebuilder/insertroutedata(_:completion:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutroutebuilder/insertroutedata(_:completion:)
kind: method
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# insertRouteData(_:completion:)

*Instance Method*

Adds route data to the builder.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
func insertRouteData(_ routeData: [CLLocation], completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func insertRouteData(_ routeData: [CLLocation]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `routeData`: An array containing one or more location objects.
- `completion`: A block called after the system adds the collection data to the builder. The system passes the block the following parameters:

  - **`success`**: A Boolean value that indicates whether the  builder successfully received the route data.
- **`error`**: An object that describes the error, if an error has occurred; otherwise, `nil`.

## Mentioned in

- [Creating a workout route](../creating-a-workout-route.md)

## Discussion

Use this method to asynchronously add one or more [`CLLocation`](../../corelocation/cllocation.md) objects to the series. The [`CLLocation`](../../corelocation/cllocation.md) objects may be inserted in any order; the builder sorts them by date when finalizing the route.

## See Also

### Building the route

- [`finishRoute(with:metadata:completion:)`](finishroute(with_metadata_completion_)~74df6b.md) — Creates, saves, and associates the route with the provided workout.
- [`addMetadata(_:completion:)`](addmetadata(__completion_)~b72d5e.md) — Adds metadata to the builder.
