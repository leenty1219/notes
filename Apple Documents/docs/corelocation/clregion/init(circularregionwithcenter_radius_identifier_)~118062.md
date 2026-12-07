---
title: "init(circularRegionWithCenter:radius:identifier:)"
path: /documentation/corelocation/clregion/init(circularregionwithcenter:radius:identifier:)
url: https://developer.apple.com/documentation/corelocation/clregion/init(circularregionwithcenter:radius:identifier:)
kind: init
module: Core Location
platforms: "macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)"
---

# init(circularRegionWithCenter:radius:identifier:)

*Initializer*

Initializes and returns a region object defining a circular area.

**Availability:** macOS 10.7+ (deprecated 10.10), watchOS 2.0+ (deprecated 2.0)

```swift
init(circularRegionWithCenter center: CLLocationCoordinate2D, radius: CLLocationDistance, identifier: String)
```

## Parameters

- `center`: The center point of the region.
- `radius`: The distance (measured in meters) from the center point that marks the boundary of the region.
- `identifier`: A unique identifier to associate with the region object. You use this identifier to differentiate regions within your application. This value must not be `nil`.

## Return Value

An initialized region object.

## Discussion

In iOS, use a [`CLCircularRegion`](../clcircularregion.md) object to manage geographic regions.

## See Also

### Deprecated

- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value indicating whether the region contains the specified coordinate. *(deprecated)*
- [`center`](center.md) — The center point of the region. *(deprecated)*
- [`radius`](radius.md) — The radius (measured in meters) that defines the region’s outer boundary. *(deprecated)*
