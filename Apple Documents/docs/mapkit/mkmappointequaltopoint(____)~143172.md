---
title: "MKMapPointEqualToPoint(_:_:)"
path: /documentation/mapkit/mkmappointequaltopoint(_:_:)
url: https://developer.apple.com/documentation/mapkit/mkmappointequaltopoint(_:_:)
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapPointEqualToPoint(_:_:)

*Function*

Returns a Boolean value that indicates whether two map points are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func MKMapPointEqualToPoint(_ point1: MKMapPoint, _ point2: MKMapPoint) -> Bool
```

## Parameters

- `point1`: The first map point.
- `point2`: The second point.

## Return Value

[`true`](../swift/true.md) if the `x` and `y` values in both points are exactly the same, or [`false`](../swift/false.md) if one or both values are different.
