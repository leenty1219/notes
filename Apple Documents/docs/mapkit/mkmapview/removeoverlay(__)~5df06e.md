---
title: "removeOverlay(_:)"
path: /documentation/mapkit/mkmapview/removeoverlay(_:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/removeoverlay(_:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# removeOverlay(_:)

*Instance Method*

Removes a single overlay object from the map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func removeOverlay(_ overlay: any MKOverlay)
```

## Parameters

- `overlay`: The overlay object to remove.

## Discussion

This method removes the overlay regardless of the level that it’s in. Removing an overlay also removes its corresponding renderer, if one is in use. If the specified overlay isn’t associated with the map view, this method does nothing.

## See Also

### Related Documentation

- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.

### Removing overlays

- [`removeOverlays(_:)`](removeoverlays(__)~cf0135.md) — Removes one or more overlay objects from the map.
