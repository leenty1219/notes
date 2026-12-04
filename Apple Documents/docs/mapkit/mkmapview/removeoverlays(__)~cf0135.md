---
title: "removeOverlays(_:)"
path: /documentation/mapkit/mkmapview/removeoverlays(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/removeoverlays(_:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# removeOverlays(_:)

*Instance Method*

Removes one or more overlay objects from the map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func removeOverlays(_ overlays: [any MKOverlay])
```

## Parameters

- `overlays`: An array of objects, each of which conforms to the [`MKOverlay`](../mkoverlay.md) protocol.

## Discussion

This method removes the specified overlays regardless of which level each one is in. Removing an overlay also removes its corresponding renderer, if one is in use. The method ignores an overlay object if it isn’t associated with the map view.

## See Also

### Related Documentation

- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.

### Removing overlays

- [`removeOverlay(_:)`](removeoverlay(__)~5df06e.md) — Removes a single overlay object from the map.
