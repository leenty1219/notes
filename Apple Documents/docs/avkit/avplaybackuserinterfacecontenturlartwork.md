---
title: "AVPlaybackUserInterfaceContentURLArtwork"
path: /documentation/avkit/avplaybackuserinterfacecontenturlartwork
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacecontenturlartwork
kind: class
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# AVPlaybackUserInterfaceContentURLArtwork

*Class*

An artwork subclass that references artwork via a URL and content type.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```swift
class AVPlaybackUserInterfaceContentURLArtwork
```

## Topics

### Instance Properties

- [`contentType`](avplaybackuserinterfacecontenturlartwork/contenttype.md) — The uniform type identifier for the artwork image data.
- [`url`](avplaybackuserinterfacecontenturlartwork/url.md) — URL pointing to the artwork image resource.

## Relationships

### Inherits From

- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Content metadata

- [`AVPlaybackUserInterfaceMetadataProviding`](avplaybackuserinterfacemetadataproviding-814y4.md) — Provides metadata information about media content including title, artwork, and content type.
- [`AVPlaybackUserInterfaceContentMetadata`](avplaybackuserinterfacecontentmetadata-swift.struct.md) — A Swift-friendly structure representing media metadata.
- [`AVPlaybackUserInterfaceContentArtwork`](avplaybackuserinterfacecontentartwork.md) — Base class representing artwork or cover art for media content.
