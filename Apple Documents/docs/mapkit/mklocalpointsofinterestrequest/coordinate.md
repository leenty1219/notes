---
title: "coordinate"
path: /documentation/mapkit/mklocalpointsofinterestrequest/coordinate
url: https://developer.apple.com/documentation/mapkit/mklocalpointsofinterestrequest/coordinate
kind: property
module: MapKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# coordinate

*Instance Property*

The center of the point of request as latitude and longitude.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var coordinate: CLLocationCoordinate2D { get }
```

## See Also

### Configuring the request parameters

- [`region`](region.md) — The region of the bounding box of the request provided or the derived bounding box of the circle created by the radius.
- [`radius`](radius.md) — The distance provided in meters or the longest distance derived from the center point to the region’s bounding box.
- [`pointOfInterestFilter`](pointofinterestfilter.md) — A filter that lists points of interest categories to include or exclude.
