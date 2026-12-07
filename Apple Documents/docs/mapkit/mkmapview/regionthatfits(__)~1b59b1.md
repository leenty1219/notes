---
title: "regionThatFits(_:)"
path: /documentation/mapkit/mkmapview/regionthatfits(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/regionthatfits(_:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# regionThatFits(_:)

*Instance Method*

Adjusts the aspect ratio of the specified region to ensure that it fits in the map view’s frame.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func regionThatFits(_ region: MKCoordinateRegion) -> MKCoordinateRegion
```

## Parameters

- `region`: The initial region whose span you want to adjust.

## Return Value

A region that is still centered on the same point of the map but whose span values are adjusted to fit in the map view’s frame.

## Discussion

You can use this method to normalize the region values before displaying them in the map. This method returns a new region that both contains the specified region and fits neatly inside the map view’s frame.

## See Also

### Adjusting map regions and rectangles

- [`mapRectThatFits(_:)`](maprectthatfits(__)~c20e55.md) — Returns a centered map rectangle with the same aspect ratio as the map view’s frame.
- [`mapRectThatFits(_:edgePadding:)`](maprectthatfits(__edgepadding_)~cf3e00.md) — Returns a centered, inset map rectangle with the same aspect ratio as the map view’s frame.
