---
title: "contains(_:)"
path: /documentation/corelocation/clregion/contains(_:)
url: https://developer.apple.com/documentation/corelocation/clregion/contains(_:)
kind: method
module: Core Location
platforms: "macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)"
---

# contains(_:)

*Instance Method*

Returns a Boolean value indicating whether the region contains the specified coordinate.

**Availability:** macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)

```swift
func contains(_ coordinate: CLLocationCoordinate2D) -> Bool
```

## Parameters

- `coordinate`: The coordinate to test against the region.

## Return Value

[`true`](../../swift/true.md) if the coordinate lies within the region’s boundaries or [`false`](../../swift/false.md) if it does not.

## Discussion

In iOS, use a [`CLCircularRegion`](../clcircularregion.md) object to manage geographic regions.

## See Also

### Deprecated

- [`init(circularRegionWithCenter:radius:identifier:)`](init(circularregionwithcenter_radius_identifier_)~118062.md) — Initializes and returns a region object defining a circular area. *(deprecated)*
- [`center`](center.md) — The center point of the region. *(deprecated)*
- [`radius`](radius.md) — The radius (measured in meters) that defines the region’s outer boundary. *(deprecated)*
