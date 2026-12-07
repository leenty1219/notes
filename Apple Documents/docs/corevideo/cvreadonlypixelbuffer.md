---
title: "CVReadOnlyPixelBuffer"
path: /documentation/corevideo/cvreadonlypixelbuffer
url: https://developer.apple.com/documentation/corevideo/cvreadonlypixelbuffer
kind: class
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVReadOnlyPixelBuffer

*Class*

CVReadOnlyPixelBuffer provides an immutable view of the pixel data held by the pixel buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class CVReadOnlyPixelBuffer
```

## Topics

### Initializers

- [`init(_:)`](cvreadonlypixelbuffer/init(__)~00a2b9.md) — Initialize a read-only pixel buffer by consuming a mutable pixel buffer value.
- [`init(unsafeBuffer:)`](cvreadonlypixelbuffer/init(unsafebuffer_)~32025e.md) — Initialize a read-only pixel buffer by transferring existing CVPixelBuffer value.

### Instance Methods

- [`withUnsafeBuffer(_:)`](cvreadonlypixelbuffer/withunsafebuffer(__)~7168e7.md)

## Relationships

### Conforms To

- [`CMSampleBuffer.Content`](../coremedia/cmsamplebuffer/content.md) — All buffer types that can be carried by sample buffer are marked by this protocol.
- [`CMSampleBuffer.ContentWithFormatDescription`](../coremedia/cmsamplebuffer/contentwithformatdescription.md) — This is a marker protocol to indicate content that always has a format description.
- [`CVBufferRepresentable`](cvbufferrepresentable.md) — CVBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVBuffer type.
- [`CVImageBufferRepresentable`](cvimagebufferrepresentable.md) — CVImageBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVImageBuffer type.
- [`CVPixelBufferRepresentable`](cvpixelbufferrepresentable.md) — CVPixelBufferRepresentable protocol is a sealed protocol intended to be implemented by the types in CoreVideo framework. This protocol facilitates Swift types that wrap a value of CVPixelBuffer type.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`InferenceValue.ViewRepresentable`](../coreai/inferencevalue/viewrepresentable.md) — A type that can provide a read-only view of itself as an inference value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Swift overlay types

- [`CVMutablePixelBuffer`](cvmutablepixelbuffer.md) — CVMutablePixelBuffer provides read-write access to the pixel data and attachments.
- [`CVPixelBufferAttributes`](cvpixelbufferattributes.md) — A partial set of pixel buffer creation attributes. This struct is useful for conveying partial requirements for pixel buffers to clients. This struct makes all properties of `CVPixelBuffer/CreationAttributes` optional.
- [`CVPixelBufferCreationAttributes`](cvpixelbuffercreationattributes.md) — Attributes needed for creating a pixel buffer.
- [`CVPixelBufferPadding`](cvpixelbufferpadding.md) — Padding pixels around the CVPixelBuffer
- [`CVPixelBufferPlaneProperties`](cvpixelbufferplaneproperties.md) — Properties of a plane of pixels in pixel buffer
- [`CVProResRawMetadata`](cvproresrawmetadata.md) — Metadata associated with ProRes RAW images.
