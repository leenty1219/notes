---
title: "CVBuffer"
path: /documentation/corevideo/cvbuffer
url: https://developer.apple.com/documentation/corevideo/cvbuffer
kind: class
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVBuffer

*Class*

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
class CVBuffer
```

## Overview

Base type for all CoreVideo buffers

## Topics

### Structures

- [`CVBuffer.Attributes`](cvbuffer/attributes.md) — A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional. *(deprecated)*
- [`CVBuffer.CreationAttributes`](cvbuffer/creationattributes.md) — Attributes needed for creating a pixel buffer. *(deprecated)*

### Type Aliases

- [`CVBuffer.OriginPosition`](cvbuffer/originposition.md) *(deprecated)*
- [`CVBuffer.Padding`](cvbuffer/padding.md) *(deprecated)*
- [`CVBuffer.PlaneProperties`](cvbuffer/planeproperties.md) *(deprecated)*
- [`CVBuffer.Size`](cvbuffer/size.md) *(deprecated)*

## Relationships

### Conforms To

- [`CMAttachmentBearerProtocol`](../coremedia/cmattachmentbearerprotocol.md) — A protocol for objects that can carry attachments.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Data types

- [`CVAttachmentMode`](cvattachmentmode.md) — The propagation modes of a Core Video buffer attachment.
