---
title: "mapView(_:viewFor:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:viewfor:)-6j267
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:viewfor:)-6j267
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# mapView(_:viewFor:)

*Instance Method*

Asks the delegate for the overlay view to use when displaying the specified overlay object.

**Availability:** iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
optional func mapView(_ mapView: MKMapView, viewFor overlay: any MKOverlay) -> MKOverlayView
```

## Parameters

- `mapView`: The map view that requests the overlay view.
- `overlay`: The object representing the overlay that the map view is about to display.

## Return Value

The view to use when presenting the specified overlay on the map. If you return `nil`, no view  displays for the specified overlay object.

## See Also

### Methods

- [`view(for:)`](../mkmapview/view(for_)-38z60~e68732.md) — Returns the view associated with the overlay object, if any. *(deprecated)*
- [`mapView(_:didAddOverlayViews:)`](mapview(__didaddoverlayviews_)~6884ef.md) — Tells the delegate when the map adds one or more overlay views to the map. *(deprecated)*
