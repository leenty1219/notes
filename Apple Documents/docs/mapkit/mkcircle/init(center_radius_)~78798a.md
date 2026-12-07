---
title: "init(center:radius:)"
path: /documentation/mapkit/mkcircle/init(center:radius:)
url: https://developer.apple.com/documentation/mapkit/mkcircle/init(center:radius:)
kind: init
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+"
---

# init(center:radius:)

*Initializer*

Creates and returns a circle object using the specified coordinate and radius.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+, watchOS 1.0+

```swift
convenience init(center coord: CLLocationCoordinate2D, radius: CLLocationDistance)
```

## Parameters

- `coord`: The center point of the circle, specified as a latitude and longitude value.
- `radius`: The radius of the circle, measured in meters from the center point.

## Return Value

A circle overlay object.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Creating a circle overlay

- [`init(mapRect:)`](init(maprect_)~1e73b4.md) — Creates and returns a circle object that derives the circular area from the specified rectangle.
