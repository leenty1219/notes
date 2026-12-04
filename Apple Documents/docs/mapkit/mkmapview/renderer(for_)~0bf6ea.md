---
title: "renderer(for:)"
path: /documentation/mapkit/mkmapview/renderer(for:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/renderer(for:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# renderer(for:)

*Instance Method*

Returns the renderer object for drawing the contents of the specified overlay object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func renderer(for overlay: any MKOverlay) -> MKOverlayRenderer?
```

## Parameters

- `overlay`: The overlay object whose renderer you want.

## Return Value

The renderer object in use for the specified overlay or `nil` if the overlay is not onscreen.

## Discussion

This method returns the renderer object that your map delegate provided in its [`mapView(_:rendererFor:)`](../mkmapviewdelegate/mapview(__rendererfor_)~e80e50.md) method.

## See Also

### Accessing overlays

- [`overlays`](overlays.md) — The overlay objects associated with the map view.
- [`overlays(in:)`](overlays(in_)~94aabd.md) — Returns overlay objects in the specified level of the map.
- [`MKOverlayLevel`](../mkoverlaylevel.md) — Constants that indicate the position of overlays relative to other content.
- [`view(for:)`](view(for_)-38z60~e68732.md) — Returns the view associated with the overlay object, if any. *(deprecated)*
