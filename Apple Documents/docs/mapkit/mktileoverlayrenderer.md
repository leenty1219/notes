---
title: "MKTileOverlayRenderer"
path: /documentation/mapkit/mktileoverlayrenderer
url: https://developer.apple.com/documentation/mapkit/mktileoverlayrenderer
kind: class
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# MKTileOverlayRenderer

*Class*

The renderer for a tile overlay that handles the drawing of bitmap images on the map surface.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
class MKTileOverlayRenderer
```

## Overview

You create instances of this class when tile overlays become visible on the map view. A renderer works closely with its associated tile overlay object to coordinate the loading and drawing of tiles at appropriate times.

For information about how to specify the tiles to display on the map, see [`MKTileOverlay`](mktileoverlay.md).

## Topics

### Creating a tile renderer

- [`init(tileOverlay:)`](mktileoverlayrenderer/init(tileoverlay_)~e6bd23.md) — Initializes and returns a tile renderer with the specified overlay object.

### Reloading the tile data

- [`reloadData()`](mktileoverlayrenderer/reloaddata().md) — Forces the tile overlay renderer to reload and redisplay the tiles.

## Relationships

### Inherits From

- [`MKOverlayRenderer`](mkoverlayrenderer.md) — The shared infrastructure for drawing overlays on the map surface.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Tiled image overlays

- [`MKTileOverlay`](mktileoverlay.md) — An overlay that covers an area of the map with tiles of bitmap images.
