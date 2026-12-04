---
title: "AVPlaybackUserInterfaceContentVideoProperties"
path: /documentation/avkit/avplaybackuserinterfacecontentvideoproperties
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontentvideoproperties
kind: class
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceContentVideoProperties

*Class*

Properties specific to video content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@interface AVPlaybackUserInterfaceContentVideoProperties : NSObject
```

## Topics

### Instance Properties

- [`presentationSize`](avplaybackuserinterfacecontentvideoproperties/presentationsize.md) — The natural pixel dimensions of the video content for layout and aspect ratio calculations.

### Instance Methods

- [`initWithPresentationSize:`](avplaybackuserinterfacecontentvideoproperties/initwithpresentationsize_~a5c24e.md) — Initializes a new video properties instance.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Content metadata

- [`AVPlaybackUserInterfaceMetadataProviding`](avplaybackuserinterfacemetadataproviding-1w04z.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfaceContentMetadata`](avplaybackuserinterfacecontentmetadata-c.class.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfaceContentMetadataTemplate`](avplaybackuserinterfacecontentmetadatatemplate.md) — A mutable template for configuring media metadata before creating immutable metadata objects.
- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.
- [`AVPlaybackUserInterfaceContentURLArtwork`](avplaybackuserinterfacecontenturlartwork.md) — An artwork subclass that references artwork via a URL and content type.
