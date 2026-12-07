---
title: "mapRectThatFits(_:edgePadding:)"
path: /documentation/mapkit/mkmapview/maprectthatfits(_:edgepadding:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/maprectthatfits(_:edgepadding:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapRectThatFits(_:edgePadding:)

*Instance Method*

Returns a centered, inset map rectangle with the same aspect ratio as the map view’s frame.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func mapRectThatFits(_ mapRect: MKMapRect, edgePadding insets: UIEdgeInsets) -> MKMapRect
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS, visionOS*

```swift
func mapRectThatFits(_ mapRect: MKMapRect, edgePadding insets: NSEdgeInsets) -> MKMapRect
```
*Platforms: macOS*

## Parameters

- `mapRect`: The initial map rectangle with the width and height you want to adjust.
- `insets`: The distance (in screen points) by which to inset the returned rectangle from the actual boundaries of the map view’s frame.

## Return Value

MapKit centers the map rectangle on the same point of the map, and adjusts the width and height to fit in the map view’s frame, minus its inset values.

## See Also

### Adjusting map regions and rectangles

- [`regionThatFits(_:)`](regionthatfits(__)~1b59b1.md) — Adjusts the aspect ratio of the specified region to ensure that it fits in the map view’s frame.
- [`mapRectThatFits(_:)`](maprectthatfits(__)~c20e55.md) — Returns a centered map rectangle with the same aspect ratio as the map view’s frame.
