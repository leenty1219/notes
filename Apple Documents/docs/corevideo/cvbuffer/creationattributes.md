---
title: "CVBuffer.CreationAttributes"
path: /documentation/corevideo/cvbuffer/creationattributes
url: https://developer.apple.com/documentation/corevideo/cvbuffer/creationattributes
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVBuffer.CreationAttributes

*Structure*

Attributes needed for creating a pixel buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CreationAttributes
```

## Topics

### Initializers

- [`init(_:)`](creationattributes/init(__)~00a2b9.md) — Convert Attributes to CreationAttributes. This init will fail if [`pixelFormatType`](creationattributes/pixelformattype.md) or [`size`](creationattributes/size.md) properties are absent. *(deprecated)*
- [`init(pixelFormatType:size:compatibility:bytesPerRowAlignment:planeAlignment:extendedPixels:)`](creationattributes/init(pixelformattype_size_compatibility_bytesperrowalignment_planealignment_extendedpixels_)~e92f07.md) *(deprecated)*

### Instance Properties

- [`backing`](creationattributes/backing-swift.property.md) — Defines how the memory for the pixel buffer backing is allocated. IOSurface backed pixel buffers can be shared between CPU and GPU also across process boundaries. Defaults to `Backing.ioSurface`. *(deprecated)*
- [`bytesPerRowAlignment`](creationattributes/bytesperrowalignment.md) — The number of bytes per row in the pixel buffer must be a multiple of this number. *(deprecated)*
- [`compatibility`](creationattributes/compatibility.md) — Defines interoperability of pixel buffers with other frameworks *(deprecated)*
- [`extendedPixels`](creationattributes/extendedpixels.md) — Sets the amount of extended pixel padding in the pixel buffer. *(deprecated)*
- [`pixelFormatType`](creationattributes/pixelformattype.md) — Format of the pixel buffer bytes *(deprecated)*
- [`planeAlignment`](creationattributes/planealignment.md) — Planes start on a byte number that’s a multiple of this value. *(deprecated)*
- [`size`](creationattributes/size.md) — Size of the buffer in pixels *(deprecated)*

### Enumerations

- [`CVBuffer.CreationAttributes.Backing`](creationattributes/backing-swift.enum.md) — Type of backing storage used by the pixel buffer *(deprecated)*

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
