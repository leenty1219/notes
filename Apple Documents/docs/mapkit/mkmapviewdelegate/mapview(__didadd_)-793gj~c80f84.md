---
title: "mapView(_:didAdd:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didadd:)-793gj
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didadd:)-793gj
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:didAdd:)

*Instance Method*

Tells the delegate when the map view adds one or more renderer objects to the map.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didAdd renderers: [MKOverlayRenderer])
```

## Parameters

- `mapView`: The map view that adds the renderer objects.
- `renderers`: The renderer objects that the map view adds.

## Discussion

The map view adds renderer objects when it needs them to draw their contents, which might be prior to those contents appearing onscreen. It calls this method to let you know that the renderer is active and in use. By the time the map view calls this method, it has already added specified renderers to the map.

## See Also

### Managing the display of overlays

- [`mapView(_:selectionAccessoryFor:)`](mapview(__selectionaccessoryfor_)~1b76cb.md) — Specifies the accessory to display for a selected annotation
- [`mapView(_:rendererFor:)`](mapview(__rendererfor_)~e80e50.md) — Asks the delegate for a renderer object to use when drawing the specified overlay.
- [`mapView(_:viewFor:)`](mapview(__viewfor_)-6j267~ddd467.md) — Asks the delegate for the overlay view to use when displaying the specified overlay object. *(deprecated)*
- [`mapView(_:didAddOverlayViews:)`](mapview(__didaddoverlayviews_)~6884ef.md) — Tells the delegate when the map adds one or more overlay views to the map. *(deprecated)*
