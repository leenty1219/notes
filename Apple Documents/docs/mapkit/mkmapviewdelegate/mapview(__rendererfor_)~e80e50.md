---
title: "mapView(_:rendererFor:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:rendererfor:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:rendererfor:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:rendererFor:)

*Instance Method*

Asks the delegate for a renderer object to use when drawing the specified overlay.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, rendererFor overlay: any MKOverlay) -> MKOverlayRenderer
```

## Parameters

- `mapView`: The map view that requests the renderer object.
- `overlay`: The overlay object that the map view is about to display.

## Return Value

The renderer to use when presenting the specified overlay on the map.

## Discussion

Implement this method and use it to provide an appropriate renderer object for your overlays. The renderer object is responsible for drawing the contents of your overlay when the map view requests it to. MapKit supports many different types of standard renderer objects and you may also define your own custom renderers.

## See Also

### Managing the display of overlays

- [`mapView(_:selectionAccessoryFor:)`](mapview(__selectionaccessoryfor_)~1b76cb.md) — Specifies the accessory to display for a selected annotation
- [`mapView(_:didAdd:)`](mapview(__didadd_)-793gj~c80f84.md) — Tells the delegate when the map view adds one or more renderer objects to the map.
- [`mapView(_:viewFor:)`](mapview(__viewfor_)-6j267~ddd467.md) — Asks the delegate for the overlay view to use when displaying the specified overlay object. *(deprecated)*
- [`mapView(_:didAddOverlayViews:)`](mapview(__didaddoverlayviews_)~6884ef.md) — Tells the delegate when the map adds one or more overlay views to the map. *(deprecated)*
