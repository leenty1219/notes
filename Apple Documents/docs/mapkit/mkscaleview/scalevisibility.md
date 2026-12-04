---
title: "scaleVisibility"
path: /documentation/mapkit/mkscaleview/scalevisibility
url: https://developer.apple.com/documentation/mapkit/mkscaleview/scalevisibility
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+"
---

# scaleVisibility

*Instance Property*

The visibility of the scale view.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, tvOS 11.0+, visionOS 1.0+

```swift
var scaleVisibility: MKFeatureVisibility { get set }
```

## Discussion

You can configure a scale view to be visible all the time or only when the scale of the map changes.

## See Also

### Getting the scale view attributes

- [`mapView`](mapview.md) — The map view that provides the scale information to the scale view.
- [`legendAlignment`](legendalignment.md) — The alignment of the distance information in the scale view.
- [`MKScaleView.Alignment`](alignment.md) — Constants that indicate how the framework should align measurements.
