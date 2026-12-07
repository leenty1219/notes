---
title: "MKTileOverlayPath"
path: /documentation/mapkit/mktileoverlaypath
url: https://developer.apple.com/documentation/mapkit/mktileoverlaypath
kind: struct
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# MKTileOverlayPath

*Structure*

Values that specify the path indexes for a single overlay tile.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct MKTileOverlayPath
```

## Topics

### Creating a tile overlay path

- [`init()`](mktileoverlaypath/init().md) — Creates a new tile overlay path.
- [`init(x:y:z:contentScaleFactor:)`](mktileoverlaypath/init(x_y_z_contentscalefactor_)~6432a6.md) — Creates a new overlay path with the specified indexes and content scale factor.

### Instance properties

- [`x`](mktileoverlaypath/x.md) — The index of the tile along the x-axis of the map.
- [`y`](mktileoverlaypath/y.md) — The index of the tile along the y-axis of the map.
- [`z`](mktileoverlaypath/z.md) — The index of the tile along the z-axis of the map.
- [`contentScaleFactor`](mktileoverlaypath/contentscalefactor.md) — The tile’s intended screen scale factor.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Customizing the loading of tiles

- [`urlTemplate`](mktileoverlay/urltemplate.md) — The template for generating tile image URLs.
- [`url(forTilePath:)`](mktileoverlay/url(fortilepath_)~81ee69.md) — Returns the URL to use to access the specified tile.
- [`loadTile(at:result:)`](mktileoverlay/loadtile(at_result_)~034208.md) — Loads the specified tile asynchronously.
