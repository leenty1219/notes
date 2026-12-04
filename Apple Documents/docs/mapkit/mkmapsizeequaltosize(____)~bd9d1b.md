---
title: "MKMapSizeEqualToSize(_:_:)"
path: /documentation/mapkit/mkmapsizeequaltosize(_:_:)
url: https://developer.apple.com/documentation/mapkit/mkmapsizeequaltosize(_:_:)
kind: func
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKMapSizeEqualToSize(_:_:)

*Function*

Returns a Boolean value that indicates whether two map sizes are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func MKMapSizeEqualToSize(_ size1: MKMapSize, _ size2: MKMapSize) -> Bool
```

## Parameters

- `size1`: The first map size.
- `size2`: The second map size.

## Return Value

[`true`](../swift/true.md) if the `width` and `height` values in both sizes are exactly the same, or [`false`](../swift/false.md) if one or both values are different.
