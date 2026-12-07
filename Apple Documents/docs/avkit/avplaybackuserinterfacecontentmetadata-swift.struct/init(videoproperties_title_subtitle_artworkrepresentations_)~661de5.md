---
title: "init(videoProperties:title:subtitle:artworkRepresentations:)"
path: /documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct/init(videoproperties:title:subtitle:artworkrepresentations:)
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct/init(videoproperties:title:subtitle:artworkrepresentations:)
kind: init
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# init(videoProperties:title:subtitle:artworkRepresentations:)

*Initializer*

Creates a new metadata object.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
init(videoProperties: AVPlaybackUserInterfaceContentMetadata.VideoProperties? = nil, title: String? = nil, subtitle: String? = nil, artworkRepresentations: [AVPlaybackUserInterfaceContentArtwork] = [])
```

## Parameters

- `videoProperties`: Properties describing the video content, or `nil` for content without video.
- `title`: Primary title or name of the media content.
- `subtitle`: Secondary descriptive text.
- `artworkRepresentations`: Array of available artwork representations in various formats and sizes.
