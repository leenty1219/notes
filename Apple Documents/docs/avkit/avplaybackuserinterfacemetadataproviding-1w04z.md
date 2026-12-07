---
title: "AVPlaybackUserInterfaceMetadataProviding"
path: /documentation/avkit/avplaybackuserinterfacemetadataproviding-1w04z
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemetadataproviding-1w04z
kind: protocol
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceMetadataProviding

*Protocol*

Provides metadata information about media content including title, artwork, and content type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@protocol AVPlaybackUserInterfaceMetadataProviding <NSObject>
```

## Topics

### Instance Properties

- [`metadata`](avplaybackuserinterfacemetadataproviding-1w04z/metadata.md) — The metadata object containing information about the media content. Must be key-value observable.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Inherited By

- [`AVPlaybackUserInterfaceControllable`](avplaybackuserinterfacecontrollable-7ti30.md) — A comprehensive protocol that provides complete media control and information for playback, timeline navigation, audio/subtitle selection, volume control, and metadata access.

## See Also

### Content metadata

- [`AVPlaybackUserInterfaceContentMetadata`](avplaybackuserinterfacecontentmetadata-c.class.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfaceContentMetadataTemplate`](avplaybackuserinterfacecontentmetadatatemplate.md) — A mutable template for configuring media metadata before creating immutable metadata objects.
- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.
- [`AVPlaybackUserInterfaceContentURLArtwork`](avplaybackuserinterfacecontenturlartwork.md) — An artwork subclass that references artwork via a URL and content type.
- [`AVPlaybackUserInterfaceContentVideoProperties`](avplaybackuserinterfacecontentvideoproperties.md) — Properties specific to video content.
