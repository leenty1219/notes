---
title: "radius"
path: /documentation/corelocation/clregion/radius
url: https://developer.apple.com/documentation/corelocation/clregion/radius
kind: property
module: Core Location
platforms: "macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)"
---

# radius

*Instance Property*

The radius (measured in meters) that defines the region’s outer boundary.

**Availability:** macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)

```swift
var radius: CLLocationDistance { get }
```

## Discussion

In iOS, use a [`CLCircularRegion`](../clcircularregion.md) object to manage geographic regions.

## See Also

### Deprecated

- [`init(circularRegionWithCenter:radius:identifier:)`](init(circularregionwithcenter_radius_identifier_)~118062.md) — Initializes and returns a region object defining a circular area. *(deprecated)*
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value indicating whether the region contains the specified coordinate. *(deprecated)*
- [`center`](center.md) — The center point of the region. *(deprecated)*
