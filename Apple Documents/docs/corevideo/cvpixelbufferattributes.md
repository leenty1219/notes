---
title: "CVPixelBufferAttributes"
path: /documentation/corevideo/cvpixelbufferattributes
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferattributes
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelBufferAttributes

*Structure*

A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@dynamicMemberLookup struct CVPixelBufferAttributes
```

## Topics

### Initializers

- [`init(_:)`](cvpixelbufferattributes/init(__)~00a2b9.md) — Convert CreationAttributes to Attributes
- [`init(merging:)`](cvpixelbufferattributes/init(merging_)~376492.md) — Resolve multiple attribute specifications into a single instance.
- [`init(pixelFormatTypes:size:compatibility:bytesPerRowAlignment:planeAlignment:extendedPixels:)`](cvpixelbufferattributes/init(pixelformattypes_size_compatibility_bytesperrowalignment_planealignment_extendedpixels_)~e609c1.md)
- [`init(rawAttributes:)`](cvpixelbufferattributes/init(rawattributes_)~0f8ce9.md) — Create an instance using a freeform attribute dictionary

### Instance Properties

- [`attachments`](cvpixelbufferattributes/attachments.md) — Attachments to set on the pixel buffer.
- [`pixelFormatTypes`](cvpixelbufferattributes/pixelformattypes.md) — Allow multiple pixel formats to be specified in attributes
- [`rawAttributes`](cvpixelbufferattributes/rawattributes.md)

### Subscripts

- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-16n5o~1175ce.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-2fcvp~52bf5b.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-2kg2b~011d1b.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-4r0es~53667a.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-63jp4~224630.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-7nhki~31e420.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-95xgt~c9e854.md)
- [`subscript(dynamicMember:)`](cvpixelbufferattributes/subscript(dynamicmember_)-jo6l~6da962.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Swift overlay types

- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.
- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVPixelBufferCreationAttributes`](cvpixelbuffercreationattributes.md) — Attributes needed for creating a pixel buffer.
- [`CVPixelBufferPadding`](cvpixelbufferpadding.md) — Padding pixels around the CVPixelBuffer
- [`CVPixelBufferPlaneProperties`](cvpixelbufferplaneproperties.md) — Properties of a plane of pixels in pixel buffer
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
