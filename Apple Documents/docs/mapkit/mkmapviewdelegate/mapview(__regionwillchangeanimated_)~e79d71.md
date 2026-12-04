---
title: "mapView(_:regionWillChangeAnimated:)"
path: /documentation/mapkit/mkmapviewdelegate/mapview(_:regionwillchangeanimated:)
url: https://developer.apple.com/documentation/mapkit/mkmapviewdelegate/mapview(_:regionwillchangeanimated:)
kind: method
module: MapKit
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# mapView(_:regionWillChangeAnimated:)

*Instance Method*

Tells the delegate when the region the map view is displaying is about to change.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
optional func mapView(_ mapView: MKMapView, regionWillChangeAnimated animated: Bool)
```

## Parameters

- `mapView`: The map view with the visible region that’s about to change.
- `animated`: If [`true`](../../swift/true.md), the map view animates the change to the new region. If [`false`](../../swift/false.md), the map view makes the change immediately.

## Discussion

The framework calls this method at the beginning of a change to the map’s visible region.

## See Also

### Related Documentation

- [Location and Maps Programming Guide](https://developer.apple.com/library/archive/documentation/UserExperience/Conceptual/LocationAwarenessPG/Introduction/Introduction.html#//apple_ref/doc/uid/TP40009497)

### Responding to map position changes

- [`mapViewDidChangeVisibleRegion(_:)`](mapviewdidchangevisibleregion(__)~651726.md) — Tells the delegate when the map view’s visible region changes.
- [`mapView(_:regionDidChangeAnimated:)`](mapview(__regiondidchangeanimated_)~27ea40.md) — Tells the delegate when the region the map view is displaying changes.
