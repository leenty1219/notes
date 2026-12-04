---
title: "CVImageBufferRepresentable"
path: /documentation/corevideo/cvimagebufferrepresentable
url: https://developer.apple.com/documentation/corevideo/cvimagebufferrepresentable
kind: protocol
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVImageBufferRepresentable

*Protocol*

CVImageBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVImageBuffer type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol CVImageBufferRepresentable : CVBufferRepresentable, ~Copyable
```

## Topics

### Instance Properties

- [`cleanRect`](cvimagebufferrepresentable/cleanrect.md) — Source rectangle of a CVImageBuffer that represents the clean aperture of the buffer in encoded pixels. For example, an NTSC DV frame would return a CGRect with an origin of 8,0 and a size of 704,480. Note that the origin of this rect is...
- [`colorSpace`](cvimagebufferrepresentable/colorspace.md) — Color space of the image if specified
- [`displaySize`](cvimagebufferrepresentable/displaysize.md) — Nominal output display size (in square pixels) of a CVImageBuffer. For example, for an NTSC DV frame this would be 640x480
- [`encodedSize`](cvimagebufferrepresentable/encodedsize.md) — Full encoded dimensions of a CVImageBuffer.  For example, for an NTSC DV frame this would be 720x480
- [`originPosition`](cvimagebufferrepresentable/originposition.md) — Position of {0, 0} coordinates in the image

## Relationships

### Inherits From

- [`CVBufferRepresentable`](cvbufferrepresentable.md) — CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.

### Inherited By

- [`CVPixelBufferRepresentable`](cvpixelbufferrepresentable.md) — CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.

### Conforming Types

- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.

## See Also

### Protocols

- [`CVImageBufferAttachmentKeyDefinitions`](cvimagebufferattachmentkeydefinitions.md) — A namespace for image buffer attachment keys.
