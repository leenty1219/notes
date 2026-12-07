---
title: "mapView(_:selectionAccessoryFor:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:selectionaccessoryfor:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:selectionaccessoryfor:)
kind: method
module: MapKit
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+"
---

# mapView(_:selectionAccessoryFor:)

*Instance Method*

Specifies the accessory to display for a selected annotation

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+

```swift
optional func mapView(_ mapView: MKMapView, selectionAccessoryFor annotation: any MKAnnotation) -> MKSelectionAccessory?
```

## Parameters

- `mapView`: The map view that requests the selection accessory.
- `annotation`: The annotation.

## Discussion

Called for all selected annotations. Not all types of annotations support displaying selection accessories. For example, the map item detail selection accessory is only supported for [`MKMapItemAnnotation`](../mkmapitemannotation.md) and [`MKMapFeatureAnnotation`](../mkmapfeatureannotation.md). Please return `nil` for annotations where a selection accessory is not desired.

No accessory will be displayed if…

- nil is returned
- [`mapView(_:selectionAccessoryFor:)`](mapview(__selectionaccessoryfor_)~1b76cb.md) is not implemented
- the accessory returned is not supported for `annotation`

## See Also

### Managing the display of overlays

- [`mapView(_:rendererFor:)`](mapview(__rendererfor_)~e80e50.md) — Asks the delegate for a renderer object to use when drawing the specified overlay.
- [`mapView(_:didAdd:)`](mapview(__didadd_)-793gj~c80f84.md) — Tells the delegate when the map view adds one or more renderer objects to the map.
- [`mapView(_:viewFor:)`](mapview(__viewfor_)-6j267~ddd467.md) — Asks the delegate for the overlay view to use when displaying the specified overlay object. *(deprecated)*
- [`mapView(_:didAddOverlayViews:)`](mapview(__didaddoverlayviews_)~6884ef.md) — Tells the delegate when the map adds one or more overlay views to the map. *(deprecated)*
