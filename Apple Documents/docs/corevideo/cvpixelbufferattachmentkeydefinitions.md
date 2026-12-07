---
title: "CVPixelBufferAttachmentKeyDefinitions"
path: /documentation/corevideo/cvpixelbufferattachmentkeydefinitions
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferattachmentkeydefinitions
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVPixelBufferAttachmentKeyDefinitions

*Enumeration*

A namespace for pixel buffer attachment keys.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CVPixelBufferAttachmentKeyDefinitions
```

## Topics

### Type Properties

- [`proResRawMetadata`](cvpixelbufferattachmentkeydefinitions/proresrawmetadata.md) — ProRes RAW image metadata used for raw conversion.
- [`senselArrayPattern`](cvpixelbufferattachmentkeydefinitions/senselarraypattern.md) — Bayer pattern indicating sensel arrangement.

## Relationships

### Conforms To

- [`CVAttachmentKeyDefinitions`](cvattachmentkeydefinitions.md) — Marks a type as a collection of attachment keys for an attachment bearer.
- [`CVImageBufferAttachmentKeyDefinitions`](cvimagebufferattachmentkeydefinitions.md) — A namespace for image buffer attachment keys.

## See Also

### Protocols

- [`CVPixelBufferRepresentable`](cvpixelbufferrepresentable.md) — CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.
