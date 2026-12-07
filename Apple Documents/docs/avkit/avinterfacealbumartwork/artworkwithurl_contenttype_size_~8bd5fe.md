---
title: "artworkWithURL:contentType:size:"
path: /documentation/avkit/avinterfacealbumartwork/artworkwithurl:contenttype:size:
url: https://developer.apple.com/documentation/avkit/avinterfacealbumartwork/artworkwithurl:contenttype:size:
kind: method
module: AVKit
---

# artworkWithURL:contentType:size:

*Type Method*

Creates an artwork instance that references an image at the given URL.

```occ
+ (AVInterfaceURLAlbumArtwork *) artworkWithURL:(NSURL *) url contentType:(UTType *) type size:(CGSize) size;
```

## Parameters

- `url`: URL pointing to the artwork image resource.
- `type`: The uniform type identifier for the image data.
- `size`: The pixel dimensions of the artwork image.
