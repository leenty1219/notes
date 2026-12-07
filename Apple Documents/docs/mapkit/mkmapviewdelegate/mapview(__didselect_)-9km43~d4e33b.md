---
title: "mapView(_:didSelect:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didselect:)-9km43
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didselect:)-9km43
kind: method
module: MapKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+"
---

# mapView(_:didSelect:)

*Instance Method*

Tells the delegate when the user selects one or more annotations.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didSelect annotation: any MKAnnotation)
```

## Parameters

- `mapView`: The map view containing the annotation view.
- `annotation`: The selected annotation view.

## See Also

### Selecting annotations and annotations views

- [`mapView(_:didSelect:)`](mapview(__didselect_)-41by3~ae16b8.md) — Tells the delegate when the user selects one or more of its annotation views.
- [`mapView(_:didDeselect:)`](mapview(__diddeselect_)-yo7q~9b1e51.md) — Tells the delegate when the user deselects one or more of its annotation views.
- [`mapView(_:didDeselect:)`](mapview(__diddeselect_)-4ldss~332ce7.md) — Tells the delegate when the user deselects one or more annotations.
- [`selectableMapFeatures`](../mkmapview/selectablemapfeatures.md) — The property that describes which selectable features the map responds to.
