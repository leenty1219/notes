---
title: "mapView(_:didAddOverlayViews:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didaddoverlayviews:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didaddoverlayviews:)
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# mapView(_:didAddOverlayViews:)

*Instance Method*

Tells the delegate when the map adds one or more overlay views to the map.

**Availability:** iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
optional func mapView(_ mapView: MKMapView, didAddOverlayViews overlayViews: [Any])
```

## Parameters

- `mapView`: The map view that adds the overlay views.
- `overlayViews`: An array of [`MKOverlayView`](../mkoverlayview.md) objects representing the views that the map view adds.

## Discussion

By the time the map view calls this method, MapKit has added the specified views to the map.

## See Also

### Methods

- [`view(for:)`](../mkmapview/view(for_)-38z60~e68732.md) — Returns the view associated with the overlay object, if any. *(deprecated)*
- [`mapView(_:viewFor:)`](mapview(__viewfor_)-6j267~ddd467.md) — Asks the delegate for the overlay view to use when displaying the specified overlay object. *(deprecated)*
