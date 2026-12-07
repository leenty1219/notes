---
title: "contains(_:)"
path: /documentation/corelocation/clcircularregion/contains(_:)
url: https://developer.apple.com/documentation/corelocation/clcircularregion/contains(_:)
kind: method
module: Core Location
platforms: "iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.2)"
---

# contains(_:)

*Instance Method*

Returns a Boolean value indicating whether the geographic area contains the specified coordinate.

**Availability:** iOS 7.0+ (deprecated 27.2), iPadOS 7.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.10+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.2)

```swift
func contains(_ coordinate: CLLocationCoordinate2D) -> Bool
```

## Parameters

- `coordinate`: The coordinate to test against the region.

## Return Value

Returns [`true`](../../swift/true.md) if the coordinate lies within the region’s boundaries, or [`false`](../../swift/false.md) if it doesn’t.
