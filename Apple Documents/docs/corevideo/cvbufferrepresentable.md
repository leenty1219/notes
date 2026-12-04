---
title: "CVBufferRepresentable"
path: /documentation/corevideo/cvbufferrepresentable
url: https://developer.apple.com/documentation/corevideo/cvbufferrepresentable
kind: protocol
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVBufferRepresentable

*Protocol*

CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol CVBufferRepresentable<Buffer> : ~Copyable
```

## Topics

### Associated Types

- [`Buffer`](cvbufferrepresentable/buffer.md)

### Instance Methods

- [`withUnsafeBuffer(_:)`](cvbufferrepresentable/withunsafebuffer(__)~7168e7.md) — Access the underlying `Buffer` object. This function should be used to bridge existing code that uses the Buffer type.

## Relationships

### Inherited By

- [`CVImageBufferRepresentable`](cvimagebufferrepresentable.md) — CVImageBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVImageBuffer type.
- [`CVPixelBufferRepresentable`](cvpixelbufferrepresentable.md) — CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.

### Conforming Types

- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.

## See Also

### Protocols

- [`CVAttachmentKeyDefinitions`](cvattachmentkeydefinitions.md) — Marks a type as a collection of attachment keys for an attachment bearer.
- [`CVAttachmentModePreference`](cvattachmentmodepreference.md) — Defines preferred mode for an attachment key.
- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
