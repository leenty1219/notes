---
title: "artwork(url:contentType:size:)"
path: /documentation/avkit/avplaybackuserinterfacecontentartwork/artwork(url:contenttype:size:)
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontentartwork/artwork(url:contenttype:size:)
kind: method
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# artwork(url:contentType:size:)

*Type Method*

Creates an artwork instance that references an image at the given URL.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class func artwork(url: URL, contentType type: UTType, size: CGSize) -> AVPlaybackUserInterfaceContentURLArtwork
```

## Parameters

- `url`: URL pointing to the artwork image resource.
- `type`: The uniform type identifier for the image data.
- `size`: The pixel dimensions of the artwork image.
