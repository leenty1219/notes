---
title: "init(center:radius:)"
path: /documentation/mapkit/mklocalpointsofinterestrequest/init(center:radius:)
url: https://developer.apple.com/documentation/mapkit/mklocalpointsofinterestrequest/init(center:radius:)
kind: init
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# init(center:radius:)

*Initializer*

Creates a points of interest search request centered on the provided coordinate with the provided radius.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
init(center coordinate: CLLocationCoordinate2D, radius: CLLocationDistance)
```

## Parameters

- `coordinate`: The center point of a circular region to search.
- `radius`: The radius of the region to search in meters.

## See Also

### Creating a point of interest request

- [`init(coordinateRegion:)`](init(coordinateregion_)~5cc34a.md) — Creates a points of interest search request based on existing region.
