---
title: "mapView(_:didAdd:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:didadd:)-44xon
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:didadd:)-44xon
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:didAdd:)

*Instance Method*

Tells the delegate when the map view adds one or more annotation views to the map.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, didAdd views: [MKAnnotationView])
```

## Parameters

- `mapView`: The map view that adds the annotation views.
- `views`: An array of `MKAnnotationView` objects representing the views that the map view adds.

## Discussion

By the time the map view calls this method, MapKit has added the specified views to the map.

## See Also

### Managing annotation views

- [`mapView(_:viewFor:)`](mapview(__viewfor_)-8humz~3197c9.md) — Returns the view associated with the specified annotation object.
- [`mapView(_:annotationView:calloutAccessoryControlTapped:)`](mapview(__annotationview_calloutaccessorycontroltapped_)~fc0fae.md) — Tells the delegate when the user taps one of the annotation view’s accessory buttons.
- [`mapView(_:clusterAnnotationForMemberAnnotations:)`](mapview(__clusterannotationformemberannotations_)~6e7172.md) — Asks the delegate to provide a cluster annotation object for the specified annotations.
