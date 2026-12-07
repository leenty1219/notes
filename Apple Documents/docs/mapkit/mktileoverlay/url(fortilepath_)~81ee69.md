---
title: "url(forTilePath:)"
path: /documentation/mapkit/mktileoverlay/url(fortilepath:)
url: https://developer.apple.com/documentation/mapkit/mktileoverlay/url(fortilepath:)
kind: method
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# url(forTilePath:)

*Instance Method*

Returns the URL to use to access the specified tile.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func url(forTilePath path: MKTileOverlayPath) -> URL
```

## Parameters

- `path`: The path structure that identifies the specific tile you want. This structure incorporates the tile’s x-y coordinate at a given zoom level and scale factor.

## Return Value

The URL to use to retrieve the tile.

## Discussion

The default implementation of this method uses the template string you provide at initialization time to build a URL to the specified tile image. Subclasses can override this method and use a different scheme to provide URLs for tiles. You can locate the tiles either on a local file system or on a remote server.

## See Also

### Related Documentation

- [`init(urlTemplate:)`](init(urltemplate_)-9s8h7~0b924f.md) — Creates and returns a tile overlay object using the specified tile-access template.

### Customizing the loading of tiles

- [`urlTemplate`](urltemplate.md) — The template for generating tile image URLs.
- [`loadTile(at:result:)`](loadtile(at_result_)~034208.md) — Loads the specified tile asynchronously.
- [`MKTileOverlayPath`](../mktileoverlaypath.md) — Values that specify the path indexes for a single overlay tile.
