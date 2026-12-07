---
title: "urlTemplate"
path: /documentation/mapkit/mktileoverlay/urltemplate
url: https://developer.apple.com/documentation/mapkit/mktileoverlay/urltemplate
kind: property
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# urlTemplate

*Instance Property*

The template for generating tile image URLs.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
var urlTemplate: String? { get }
```

## Discussion

You specify this string at initialization time.

## See Also

### Related Documentation

- [`init(urlTemplate:)`](init(urltemplate_)-9s8h7~0b924f.md) — Creates and returns a tile overlay object using the specified tile-access template.

### Customizing the loading of tiles

- [`url(forTilePath:)`](url(fortilepath_)~81ee69.md) — Returns the URL to use to access the specified tile.
- [`loadTile(at:result:)`](loadtile(at_result_)~034208.md) — Loads the specified tile asynchronously.
- [`MKTileOverlayPath`](../mktileoverlaypath.md) — Values that specify the path indexes for a single overlay tile.
