---
title: "AVPlaybackUserInterfaceContentMetadata"
path: /documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontentmetadata-swift.struct
kind: struct
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceContentMetadata

*Structure*

A Swift-friendly structure representing media metadata.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
struct AVPlaybackUserInterfaceContentMetadata
```

## Overview

This structure provides metadata information about media content including title, artwork, and content type. Use this to provide rich information for playback interfaces and system integrations.

## Topics

### Structures

- [`AVPlaybackUserInterfaceContentMetadata.VideoProperties`](avplaybackuserinterfacecontentmetadata-swift.struct/videoproperties-swift.struct.md) — Properties specific to video content.

### Initializers

- [`init(videoProperties:title:subtitle:artworkRepresentations:)`](avplaybackuserinterfacecontentmetadata-swift.struct/init(videoproperties_title_subtitle_artworkrepresentations_)~661de5.md) — Creates a new metadata object.

### Instance Properties

- [`artworkRepresentations`](avplaybackuserinterfacecontentmetadata-swift.struct/artworkrepresentations.md) — Array of available artwork representations in various formats and sizes.
- [`subtitle`](avplaybackuserinterfacecontentmetadata-swift.struct/subtitle.md) — Secondary descriptive text such as artist name or episode description.
- [`title`](avplaybackuserinterfacecontentmetadata-swift.struct/title.md) — Primary title or name of the media content.
- [`videoProperties`](avplaybackuserinterfacecontentmetadata-swift.struct/videoproperties-swift.property.md) — Properties describing the video content. `nil` if the content contains no video.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Content metadata

- [`AVPlaybackUserInterfaceMetadataProviding`](avplaybackuserinterfacemetadataproviding-814y4.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.
- [`AVPlaybackUserInterfaceContentURLArtwork`](avplaybackuserinterfacecontenturlartwork.md) — An artwork subclass that references artwork via a URL and content type.
