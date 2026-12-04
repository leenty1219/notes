---
title: "CVPixelBufferPlaneProperties"
path: /documentation/corevideo/cvpixelbufferplaneproperties
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferplaneproperties
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelBufferPlaneProperties

*Structure*

Properties of a plane of pixels in pixel buffer

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@frozen struct CVPixelBufferPlaneProperties
```

## Topics

### Initializers

- [`init(size:bytesPerRow:)`](cvpixelbufferplaneproperties/init(size_bytesperrow_)~ce29bf.md)

### Instance Properties

- [`bytesPerRow`](cvpixelbufferplaneproperties/bytesperrow.md) — Number of bytes in each row of the plane. Note that this may be greater than the number of bytes required for all pixels in the row.
- [`size`](cvpixelbufferplaneproperties/size.md) — Size of the plane in pixels

## Relationships

### Conforms To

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
- [`CVPixelBufferPadding`](cvpixelbufferpadding.md) — Padding pixels around the CVPixelBuffer
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
