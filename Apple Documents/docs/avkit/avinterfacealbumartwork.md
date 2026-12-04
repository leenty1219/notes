---
title: "AVInterfaceAlbumArtwork"
path: /documentation/avkit/avinterfacealbumartwork
url: https://developer.apple.com/documentation/avkit/avinterfacealbumartwork
kind: class
module: AVKit
---

# AVInterfaceAlbumArtwork

*Class*

Base class representing album artwork or cover art for media content.

```occ
@interface AVInterfaceAlbumArtwork : NSObject
```

## Overview

Use a concrete subclass such as @c AVInterfaceURLAlbumArtwork to create artwork instances.

## Topics

### Instance Properties

- [`contentType`](avinterfacealbumartwork/contenttype.md) — The uniform type identifier for the artwork image data.
- [`size`](avinterfacealbumartwork/size.md) — The pixel dimensions of the artwork image.
- [`url`](avinterfacealbumartwork/url.md) — URL pointing to the album artwork image resource.

### Instance Methods

- [`initWithURL:contentType:size:`](avinterfacealbumartwork/initwithurl_contenttype_size_~16dd32.md) — Initializes a new album artwork object with the specified image resource information.

### Type Methods

- [`artworkWithURL:contentType:size:`](avinterfacealbumartwork/artworkwithurl_contenttype_size_~8bd5fe.md) — Creates an artwork instance that references an image at the given URL.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVInterfaceURLAlbumArtwork`](avinterfaceurlalbumartwork.md) — An album artwork subclass that references artwork via a URL and content type.

### Conforms To

- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
