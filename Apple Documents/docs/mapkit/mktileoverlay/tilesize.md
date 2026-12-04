---
title: "tileSize"
path: /documentation/mapkit/mktileoverlay/tilesize
url: https://developer.apple.com/documentation/mapkit/mktileoverlay/tilesize
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# tileSize

*Instance Property*

The size (in pixels) of your tile images.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var tileSize: CGSize { get set }
```

## Discussion

On Retina displays, the system renders images pixel for pixel and doesn’t scale them. This means that if the tile size is 256 x 256 pixels and the scale factor is `2.0`, the system renders the image as if it is 128 x 128 points in size. This behavior causes the tile to appear smaller, but preserves the original image data.

The default tile size is 256 x 256 pixels.

## See Also

### Accessing the tile attributes

- [`isGeometryFlipped`](isgeometryflipped.md) — A Boolean value that indicates the orientation of tile indexes along the y-axis.
- [`minimumZ`](minimumz.md) — The minimum zoom level that the tiles of this overlay object support.
- [`maximumZ`](maximumz.md) — The maximum zoom level that the tiles of this overlay object support.
- [`canReplaceMapContent`](canreplacemapcontent.md) — A Boolean value that indicates whether the tile content is fully opaque.
