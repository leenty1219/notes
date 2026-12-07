---
title: "MKTileOverlay"
path: /documentation/mapkit/mktileoverlay
url: https://developer.apple.com/documentation/mapkit/mktileoverlay
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKTileOverlay

*Class*

An overlay that covers an area of the map with tiles of bitmap images.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKTileOverlay
```

## Overview

You use tile overlay objects to represent your own tile-based content and to coordinate the display of that content in a map view. Your tiles can supplement the underlying map content or replace it completely. A tile overlay object coordinates the loading and management of the tiles, and a corresponding [`MKTileOverlayRenderer`](mktileoverlayrenderer.md) object handles the actual drawing of the tiles on the map.

You can use a single tile overlay object to represent all of the tiles at one or more zoom levels of the map. The default tile overlay object uses a template string to build URLs so that it can locate the map tiles it needs. Each URL incorporates the x and y index of the map tile, the zoom level it’s intended for, and the scale factor corresponding to the screen resolution on which to display the tile. The default class lets you specify map tiles with indexes that start in either the upper-left corner or lower-left corner of the map. If you use a different indexing scheme for your tiles, you can also subclass and override the [`url(forTilePath:)`](mktileoverlay/url(fortilepath_)~81ee69.md) or [`loadTile(at:result:)`](mktileoverlay/loadtile(at_result_)~034208.md) methods to map between the requested tile and your custom indexing scheme.

## Topics

### Creating a tile overlay

- [`init(urlTemplate:)`](mktileoverlay/init(urltemplate_)-9s8h7~0b924f.md) — Creates and returns a tile overlay object using the specified tile-access template.

### Accessing the tile attributes

- [`tileSize`](mktileoverlay/tilesize.md) — The size (in pixels) of your tile images.
- [`isGeometryFlipped`](mktileoverlay/isgeometryflipped.md) — A Boolean value that indicates the orientation of tile indexes along the y-axis.
- [`minimumZ`](mktileoverlay/minimumz.md) — The minimum zoom level that the tiles of this overlay object support.
- [`maximumZ`](mktileoverlay/maximumz.md) — The maximum zoom level that the tiles of this overlay object support.
- [`canReplaceMapContent`](mktileoverlay/canreplacemapcontent.md) — A Boolean value that indicates whether the tile content is fully opaque.

### Customizing the loading of tiles

- [`urlTemplate`](mktileoverlay/urltemplate.md) — The template for generating tile image URLs.
- [`url(forTilePath:)`](mktileoverlay/url(fortilepath_)~81ee69.md) — Returns the URL to use to access the specified tile.
- [`loadTile(at:result:)`](mktileoverlay/loadtile(at_result_)~034208.md) — Loads the specified tile asynchronously.
- [`MKTileOverlayPath`](mktileoverlaypath.md) — Values that specify the path indexes for a single overlay tile.

### Initializers

- [`init(URLTemplate:)`](mktileoverlay/init(urltemplate_)-1wri0~f41ae3.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MKAnnotation`](mkannotation.md) — An interface for associating your content with a specific map location.
- [`MKOverlay`](mkoverlay.md) — An interface for associating content with a specific map region.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Tiled image overlays

- [`MKTileOverlayRenderer`](mktileoverlayrenderer.md) — The renderer for a tile overlay that handles the drawing of bitmap images on the map surface.
