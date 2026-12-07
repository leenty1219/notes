---
title: "CVMutablePixelBuffer"
path: /documentation/corevideo/cvmutablepixelbuffer
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVMutablePixelBuffer

*Structure*

CVMutablePixelBuffer provides read-write access to the pixel data and attachments.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CVMutablePixelBuffer
```

## Topics

### Classes

- [`CVMutablePixelBuffer.Pool`](cvmutablepixelbuffer/pool.md) — Manage and recycle pixel buffer backings.

### Initializers

- [`init(_:)`](cvmutablepixelbuffer/init(__)~00a2b9.md) — Creates a CVPixelBuffer with given attributes. It allocates the necessary memory based on the dimensions, pixel format and extended pixels described in the `CVPixelBuffer/Attributes`.
- [`init(unsafeBacking:matching:)`](cvmutablepixelbuffer/init(unsafebacking_matching_)~55fdad.md) — Creates a CVPixelBuffer backed by the given `ioSurface`. The CVPixelBuffer will retain the `ioSurface`. **IMPORTANT** If you are using IOSurface to share CVPixelBuffers between processes and those CVPixelBuffers are allocated via a CVPix...
- [`init(unsafeBuffer:)`](cvmutablepixelbuffer/init(unsafebuffer_)~32025e.md) — Initialize a mutable pixel buffer by transferring existing CVPixelBuffer value.

### Instance Properties

- [`attachments`](cvmutablepixelbuffer/attachments.md) — Access attachments of this pixel buffer.

### Instance Methods

- [`accessUnsafeMutableRawPlaneBytes(_:)`](cvmutablepixelbuffer/accessunsafemutablerawplanebytes(__)~09fe06.md) — Access the pixels in the planes contained within this buffer. The base address is locked for writing during the execution of the block.
- [`fillExtendedPixels()`](cvmutablepixelbuffer/fillextendedpixels().md) — Fills the extended pixels of the pixel buffer. This method replicates the edge pixels to fill the entire extended region of the image.
- [`withUnsafeBuffer(_:)`](cvmutablepixelbuffer/withunsafebuffer(__)~7168e7.md)

## Relationships

### Conforms To

- [`CVBufferRepresentable`](cvbufferrepresentable.md) — CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.
- [`CVImageBufferRepresentable`](cvimagebufferrepresentable.md) — CVImageBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVImageBuffer type.
- [`CVPixelBufferRepresentable`](cvpixelbufferrepresentable.md) — CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InferenceValue.MutableViewRepresentable`](../coreai/inferencevalue/mutableviewrepresentable.md) — A type that can provide a mutable view of itself as an inference value.
- [`InferenceValue.ViewRepresentable`](../coreai/inferencevalue/viewrepresentable.md) — A type that can provide a read-only view of itself as an inference value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Swift overlay types

- [`CVReadOnlyPixelBuffer`](cvreadonlypixelbuffer.md) — CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.
- [`CVPixelBufferAttributes`](cvpixelbufferattributes.md) — A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional.
- [`CVPixelBufferCreationAttributes`](cvpixelbuffercreationattributes.md) — Attributes needed for creating a pixel buffer.
- [`CVPixelBufferPadding`](cvpixelbufferpadding.md) — Padding pixels around the CVPixelBuffer
- [`CVPixelBufferPlaneProperties`](cvpixelbufferplaneproperties.md) — Properties of a plane of pixels in pixel buffer
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
