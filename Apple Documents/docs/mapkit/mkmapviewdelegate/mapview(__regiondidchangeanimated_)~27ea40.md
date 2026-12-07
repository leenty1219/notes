---
title: "mapView(_:regionDidChangeAnimated:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:regiondidchangeanimated:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:regiondidchangeanimated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:regionDidChangeAnimated:)

*Instance Method*

Tells the delegate when the region the map view is displaying changes.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, regionDidChangeAnimated animated: Bool)
```

## Parameters

- `mapView`: The map view with the visible region that changes.
- `animated`: If [`true`](../../swift/true.md), the map view animates the change to the new region.

## Discussion

The map view calls this method at the end of a change to the map’s visible region.

## See Also

### Responding to map position changes

- [`mapView(_:regionWillChangeAnimated:)`](mapview(__regionwillchangeanimated_)~e79d71.md) — Tells the delegate when the region the map view is displaying is about to change.
- [`mapViewDidChangeVisibleRegion(_:)`](mapviewdidchangevisibleregion(__)~651726.md) — Tells the delegate when the map view’s visible region changes.
