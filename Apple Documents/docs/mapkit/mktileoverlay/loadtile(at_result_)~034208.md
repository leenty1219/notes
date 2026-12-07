---
title: "loadTile(at:result:)"
path: /documentation/mapkit/mktileoverlay/loadtile(at:result:)
url: https://developer.apple.com/documentation/mapkit/mktileoverlay/loadtile(at:result:)
kind: method
module: MapKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# loadTile(at:result:)

*Instance Method*

Loads the specified tile asynchronously.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func loadTile(at path: MKTileOverlayPath, result: @escaping @Sendable (Data?, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

```swift
func loadTile(at path: MKTileOverlayPath) async throws -> Data
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS*

## Parameters

- `path`: The path structure that identifies the specific tile you want. This structure incorporates the tile’s x-y coordinate at a given zoom level and scale factor.
- `result`: The completion block to call when the tile data is available. The method can execute this block on any queue and takes the following parameters:

  - The `tileData` parameter contains the raw data that loads from the corresponding image file. You can use this data to initialize an image object. If an error occurs, this parameter is `nil`.
- The `error` parameter contains an error object if there is a problem loading the tile image. If no errors occur, this parameter is `nil`.

## Discussion

The default implementation of this method uses the [`url(forTilePath:)`](url(fortilepath_)~81ee69.md) method to retrieve the URL for the specified tile and then loads that tile into memory asynchronously using a [`URLSession`](../../foundation/urlsession.md) object. The specified tile may be located either on the local file system or on a remote server. Subclasses may override this method and implement their own custom tile-loading behavior.

When a tile overlay renderer (that is, an instance of [`MKTileOverlayRenderer`](../mktileoverlayrenderer.md)) needs to display tiles, it uses this method to request the data for each tile.

## See Also

### Customizing the loading of tiles

- [`urlTemplate`](urltemplate.md) — The template for generating tile image URLs.
- [`url(forTilePath:)`](url(fortilepath_)~81ee69.md) — Returns the URL to use to access the specified tile.
- [`MKTileOverlayPath`](../mktileoverlaypath.md) — Values that specify the path indexes for a single overlay tile.
