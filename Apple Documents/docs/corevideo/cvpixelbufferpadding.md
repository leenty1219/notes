---
title: "CVPixelBufferPadding"
path: /documentation/corevideo/cvpixelbufferpadding
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpadding
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelBufferPadding

*Structure*

Padding pixels around the CVPixelBuffer

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen struct CVPixelBufferPadding
```

## Topics

### Initializers

- [`init(left:right:top:bottom:)`](cvpixelbufferpadding/init(left_right_top_bottom_)~afb71d.md)

### Instance Properties

- [`bottom`](cvpixelbufferpadding/bottom.md) — Pixel row padding at the bottom
- [`left`](cvpixelbufferpadding/left.md) — Pixel column padding to the left
- [`right`](cvpixelbufferpadding/right.md) — Pixel column padding to the right
- [`top`](cvpixelbufferpadding/top.md) — Pixel row padding at the top

### Type Properties

- [`zero`](cvpixelbufferpadding/zero.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Swift overlay types

- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.
- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVPixelBufferAttributes`](cvpixelbufferattributes.md) — A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional.
- [`CVPixelBufferCreationAttributes`](cvpixelbuffercreationattributes.md) — Attributes needed for creating a pixel buffer.
- [`CVPixelBufferPlaneProperties`](cvpixelbufferplaneproperties.md) — Properties of a plane of pixels in pixel buffer
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
