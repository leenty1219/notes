---
title: "overlays(in:)"
path: /documentation/mapkit/mkmapview/overlays(in:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/overlays(in:)
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# overlays(in:)

*Instance Method*

Returns overlay objects in the specified level of the map.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func overlays(in level: MKOverlayLevel) -> [any MKOverlay]
```

## Parameters

- `level`: The map level whose overlays you want. For a list of possible values for this parameter, see [`MKOverlayLevel`](../mkoverlaylevel.md).

## Return Value

An array of objects conforming to the [`MKOverlay`](../mkoverlay.md) protocol that display in the specified map level. If there are no overlays at the specified level, this method returns an empty array.

## Discussion

You can use this method to get all of the overlays assigned to a specific map level, which might be a subset of the complete set of overlay objects. For overlapping overlay objects, the order of objects in the array represents their visual order when displayed on the map, with objects in the beginning of the array located behind those at later indexes.

## See Also

### Related Documentation

- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:level:)`](addoverlay(__level_)~6b4996.md) — Adds the overlay object to the map at the specified level.

### Accessing overlays

- [`overlays`](overlays.md) — The overlay objects associated with the map view.
- [`renderer(for:)`](renderer(for_)~0bf6ea.md) — Returns the renderer object for drawing the contents of the specified overlay object.
- [`MKOverlayLevel`](../mkoverlaylevel.md) — Constants that indicate the position of overlays relative to other content.
- [`view(for:)`](view(for_)-38z60~e68732.md) — Returns the view associated with the overlay object, if any. *(deprecated)*
