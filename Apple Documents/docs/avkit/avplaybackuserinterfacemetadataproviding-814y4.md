---
title: "AVPlaybackUserInterfaceMetadataProviding"
path: /documentation/avkit/avplaybackuserinterfacemetadataproviding-814y4
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemetadataproviding-814y4
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceMetadataProviding

*Protocol*

Provides metadata information about media content including title, artwork, and content type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
@MainActor protocol AVPlaybackUserInterfaceMetadataProviding : AnyObject, Observable
```

## Topics

### Instance Properties

- [`metadata`](avplaybackuserinterfacemetadataproviding-814y4/metadata.md) — The metadata object containing information about the media content.

## Relationships

### Inherits From

- [`Observable`](../observation/observable.md) — A type that emits notifications to observers when underlying data changes.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-92fri.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Content metadata

- [`AVPlaybackUserInterfaceContentMetadata`](avplaybackuserinterfacecontentmetadata-swift.struct.md) — A Swift-friendly structure representing media metadata.
- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.
- [`AVPlaybackUserInterfaceContentURLArtwork`](avplaybackuserinterfacecontenturlartwork.md) — An artwork subclass that references artwork via a URL and content type.
