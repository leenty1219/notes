---
title: "albumArtworkRepresentations"
path: /documentation/avkit/avinterfacemetadata/albumartworkrepresentations
url: https://developer.apple.com/documentation/avkit/avinterfacemetadata/albumartworkrepresentations
kind: property
module: AVKit
---

# albumArtworkRepresentations

*Instance Property*

Array of available album artwork representations in various formats and sizes for this media content. Multiple representations allow the system to choose the most appropriate artwork for different display contexts (thumbnails, full-screen, high-DPI displays). Each representation specifies its dimensions, format, and URL for optimal loading and display performance.

```occ
@property (nonatomic, copy, readonly) NSArray<AVInterfaceAlbumArtwork *> * albumArtworkRepresentations;
```
