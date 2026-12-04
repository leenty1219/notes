---
title: "mapView(_:didSelect:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didselect:)-41by3
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didselect:)-41by3
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:didSelect:)

*Instance Method*

Tells the delegate when the user selects one or more of its annotation views.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didSelect view: MKAnnotationView)
```

## Parameters

- `mapView`: The map view containing the annotation view.
- `view`: The selected annotation view.

## Discussion

You can use this method to track changes in the selection state of annotation views.

## See Also

### Selecting annotations and annotations views

- [`mapView(_:didDeselect:)`](mapview(__diddeselect_)-yo7q~9b1e51.md) — Tells the delegate when the user deselects one or more of its annotation views.
- [`mapView(_:didDeselect:)`](mapview(__diddeselect_)-4ldss~332ce7.md) — Tells the delegate when the user deselects one or more annotations.
- [`mapView(_:didSelect:)`](mapview(__didselect_)-9km43~d4e33b.md) — Tells the delegate when the user selects one or more annotations.
- [`selectableMapFeatures`](../mkmapview/selectablemapfeatures.md) — The property that describes which selectable features the map responds to.
