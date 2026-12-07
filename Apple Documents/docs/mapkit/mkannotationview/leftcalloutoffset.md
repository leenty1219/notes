---
title: "leftCalloutOffset"
path: /documentation/mapkit/mkannotationview/leftcalloutoffset
url: https://developer.apple.com/documentation/mapkit/mkannotationview/leftcalloutoffset
kind: property
module: MapKit
platforms: "Mac Catalyst 13.0+, macOS 10.9+"
---

# leftCalloutOffset

*Instance Property*

The offset in points from the middle-left of the annotation view.

**Availability:** Mac Catalyst 13.0+, macOS 10.9+

```swift
var leftCalloutOffset: CGPoint { get set }
```

## Discussion

This property specifies where the map view shows the anchor of the callout when it orients off the left side of the annotation view.

## See Also

### Managing callout views

- [`accessoryOffset`](accessoryoffset.md) — An offset that changes the accessory’s default anchor point.
- [`canShowCallout`](canshowcallout.md) — A Boolean value that indicates whether the annotation view is able to display extra information in a callout.
- [`leftCalloutAccessoryView`](leftcalloutaccessoryview.md) — The view to display on the left side of the standard callout.
- [`rightCalloutAccessoryView`](rightcalloutaccessoryview.md) — The view to display on the right side of the standard callout.
- [`detailCalloutAccessoryView`](detailcalloutaccessoryview.md) — The detail accessory view to use in the standard callout.
- [`rightCalloutOffset`](rightcalloutoffset.md) — The offset in points from the middle-right of the annotation view.
