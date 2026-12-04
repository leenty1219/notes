---
title: "CVImageBufferGetEncodedSize(_:)"
path: /documentation/corevideo/cvimagebuffergetencodedsize(_:)
url: https://developer.apple.com/documentation/corevideo/cvimagebuffergetencodedsize(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVImageBufferGetEncodedSize(_:)

*Function*

Returns the full encoded dimensions of a Core Video image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVImageBufferGetEncodedSize(_ imageBuffer: CVImageBuffer) -> CGSize
```

## Parameters

- `imageBuffer`: The image buffer containing the encoded size to retrieve.

## Return Value

A [`CGSize`](../corefoundation/cgsize.md) structure defining the full encoded size of the image buffer. The size is zero if you pass a value for the image buffer that isn’t a [`CVImageBuffer`](cvimagebuffer.md) type.

## Discussion

For example, for an NTSC DV frame, this function returns an encoded size of 720 x 480. When you create a [`CIImage`](../coreimage/ciimage.md) object from a Core Video image buffer, use this call to retrieve the image size.

## See Also

### Inspecting image buffers

- [`CVImageBufferGetCleanRect(_:)`](cvimagebuffergetcleanrect(__)~a60ab1.md) — Returns the source rectangle of a Core Video image buffer that represents the clean aperture of the buffer in encoded pixels.
- [`CVImageBufferGetColorSpace(_:)`](cvimagebuffergetcolorspace(__)~86edc6.md) — Returns the color space of a Core Video image buffer.
- [`CVImageBufferGetDisplaySize(_:)`](cvimagebuffergetdisplaysize(__)~800e6e.md) — Returns the nominal output display size, in square pixels, of a Core Video image buffer.
- [`CVImageBufferIsFlipped(_:)`](cvimagebufferisflipped(__)~eb6441.md) — Returns a Boolean value indicating whether the image is vertically flipped.
