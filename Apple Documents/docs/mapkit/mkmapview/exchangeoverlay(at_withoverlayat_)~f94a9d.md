---
title: "exchangeOverlay(at:withOverlayAt:)"
path: /documentation/mapkit/mkmapview/exchangeoverlay(at:withoverlayat:)
url: https://developer.apple.com/documentation/mapkit/mkmapview/exchangeoverlay(at:withoverlayat:)
kind: method
module: MapKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# exchangeOverlay(at:withOverlayAt:)

*Instance Method*

Exchanges the position of two overlay objects at the specified index.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func exchangeOverlay(at index1: Int, withOverlayAt index2: Int)
```

## Parameters

- `index1`: The index of an overlay in the [`MKOverlayLevel.aboveLabels`](../mkoverlaylevel/abovelabels.md) map level.
- `index2`: The index of another overlay in the [`MKOverlayLevel.aboveLabels`](../mkoverlaylevel/abovelabels.md) map level.

## Discussion

If you need to exchange overlays in other map levels, use the [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) method.

## See Also

### Adding and inserting overlays

- [`addOverlay(_:level:)`](addoverlay(__level_)~6b4996.md) — Adds the overlay object to the map at the specified level.
- [`addOverlays(_:level:)`](addoverlays(__level_)~2e7831.md) — Adds an array of overlay objects to the map at the specified level.
- [`addOverlay(_:)`](addoverlay(__)~e8830c.md) — Adds a single overlay object to the map.
- [`addOverlays(_:)`](addoverlays(__)~0f1b09.md) — Adds an array of overlay objects to the map.
- [`insertOverlay(_:at:level:)`](insertoverlay(__at_level_)~3f7964.md) — Inserts an overlay object into the level at the specified index.
- [`insertOverlay(_:at:)`](insertoverlay(__at_)~857264.md) — Inserts an overlay object into the list associated with the map.
- [`insertOverlay(_:above:)`](insertoverlay(__above_)~807ce9.md) — Inserts one overlay object above another.
- [`insertOverlay(_:below:)`](insertoverlay(__below_)~6f90fc.md) — Inserts one overlay object below another.
- [`exchangeOverlay(_:with:)`](exchangeoverlay(__with_)~acda5a.md) — Exchanges the positions of two overlay objects.
