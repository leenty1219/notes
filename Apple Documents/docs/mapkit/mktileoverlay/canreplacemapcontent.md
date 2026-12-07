---
title: "canReplaceMapContent"
path: /documentation/mapkit/mktileoverlay/canreplacemapcontent
url: https://developer.apple.com/documentation/mapkit/mktileoverlay/canreplacemapcontent
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# canReplaceMapContent

*Instance Property*

A Boolean value that indicates whether the tile content is fully opaque.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var canReplaceMapContent: Bool { get set }
```

## Discussion

If the tile content you provide can cover the entire drawing area with opaque content, set this property to [`true`](../../swift/true.md). Doing so serves as a hint to the map view that it doesn’t need to draw any additional content underneath your tiles. Set this property to [`false`](../../swift/false.md) if your tiles contain any transparency.

The default value for this property is [`false`](../../swift/false.md).

## See Also

### Accessing the tile attributes

- [`tileSize`](tilesize.md) — The size (in pixels) of your tile images.
- [`isGeometryFlipped`](isgeometryflipped.md) — A Boolean value that indicates the orientation of tile indexes along the y-axis.
- [`minimumZ`](minimumz.md) — The minimum zoom level that the tiles of this overlay object support.
- [`maximumZ`](maximumz.md) — The maximum zoom level that the tiles of this overlay object support.
