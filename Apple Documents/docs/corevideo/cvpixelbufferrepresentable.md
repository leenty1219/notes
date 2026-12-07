---
title: "CVPixelBufferRepresentable"
path: /documentation/corevideo/cvpixelbufferrepresentable
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferrepresentable
kind: protocol
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelBufferRepresentable

*Protocol*

CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol CVPixelBufferRepresentable : CVImageBufferRepresentable, ~Copyable
```

## Topics

### Instance Properties

- [`attachments`](cvpixelbufferrepresentable/attachments-swift.property.md) — Access attachments of this pixel buffer.
- [`creationAttributes`](cvpixelbufferrepresentable/creationattributes.md) — Attributes used for creating this pixel buffer
- [`extendedPixels`](cvpixelbufferrepresentable/extendedpixels.md) — Padding pixels around this pixel buffer
- [`isPlanar`](cvpixelbufferrepresentable/isplanar.md) — True if the buffer was created with support for one or more planes.
- [`pixelFormatType`](cvpixelbufferrepresentable/pixelformattype.md) — Pixel format of this pixel buffer
- [`planeCount`](cvpixelbufferrepresentable/planecount.md) — Number of planes in this pixel buffer. This value will always be greater than 0. `planeCount` is more efficient to access than count property of `planes`. A non-planar pixel buffer implicitly defines a single plane. To check if the pixel...
- [`planeProperties`](cvpixelbufferrepresentable/planeproperties.md) — Properties of all the planes in this pixel buffer. This array will contain at least one element. In case of non-planar pixel buffers, the first value represents the entire pixel data.
- [`size`](cvpixelbufferrepresentable/size.md) — Size of the pixel buffer in pixels

### Instance Methods

- [`accessUnsafeRawPlaneBytes(_:)`](cvpixelbufferrepresentable/accessunsaferawplanebytes(__)~080972.md) — Access the pixels in the planes contained within this buffer. The base address is locked for reading during the execution of the block.
- [`isCompatibleWith(_:)`](cvpixelbufferrepresentable/iscompatiblewith(__)-9fsoy~efcec9.md) — Returns `true` if the pixel buffer is compatible with the specified attributes.
- [`isCompatibleWith(_:)`](cvpixelbufferrepresentable/iscompatiblewith(__)-b775~c17683.md) — Returns `true` if the pixel buffer is compatible with the specified creation attributes.
- [`withUnsafeBackingIOSurfaceIfPresent(_:)`](cvpixelbufferrepresentable/withunsafebackingiosurfaceifpresent(__)~1f218d.md) — Access the IOSurface backing the pixel buffer if present.

### Type Aliases

- [`CVPixelBufferRepresentable.Attachments`](cvpixelbufferrepresentable/attachments-swift.typealias.md)

## Relationships

### Inherits From

- [`CVBufferRepresentable`](cvbufferrepresentable.md) — CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.
- [`CVImageBufferRepresentable`](cvimagebufferrepresentable.md) — CVImageBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVImageBuffer type.

### Conforming Types

- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.

## See Also

### Protocols

- [`CVPixelBufferAttachmentKeyDefinitions`](cvpixelbufferattachmentkeydefinitions.md) — A namespace for pixel buffer attachment keys.
