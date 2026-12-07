---
title: "compassVisibility"
path: /documentation/mapkit/mkcompassbutton/compassvisibility
url: https://developer.apple.com/documentation/mapkit/mkcompassbutton/compassvisibility
kind: property
module: MapKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 11.0+, visionOS 1.0+"
---

# compassVisibility

*Instance Property*

The visibility of the compass button.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 11.0+, visionOS 1.0+

```swift
var compassVisibility: MKFeatureVisibility { get set }
```

## Discussion

You can configure a compass button to be visible all the time or only when the compass heading changes.

## See Also

### Getting the compass attributes

- [`mapView`](mapview.md) — The map view that provides the heading information for the compass button.
- [`MKFeatureVisibility`](../mkfeaturevisibility.md) — Constants that indicate the visibility of different map features.
