---
title: "CVImageBufferGetColorSpace(_:)"
path: /documentation/corevideo/cvimagebuffergetcolorspace(_:)
url: https://developer.apple.com/documentation/corevideo/cvimagebuffergetcolorspace(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVImageBufferGetColorSpace(_:)

*Function*

Returns the color space of a Core Video image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVImageBufferGetColorSpace(_ imageBuffer: CVImageBuffer) -> Unmanaged<CGColorSpace>?
```

## Parameters

- `imageBuffer`: The image buffer containing the color space to retrieve.

## Return Value

The color space of the image buffer, or [`nil`](../objectivec/nil-227m0.md) if you pass a value for the image buffer that isn’t a [`CVImageBuffer`](cvimagebuffer.md) type.

## See Also

### Inspecting image buffers

- [`CVImageBufferGetCleanRect(_:)`](cvimagebuffergetcleanrect(__)~a60ab1.md) — Returns the source rectangle of a Core Video image buffer that represents the clean aperture of the buffer in encoded pixels.
- [`CVImageBufferGetDisplaySize(_:)`](cvimagebuffergetdisplaysize(__)~800e6e.md) — Returns the nominal output display size, in square pixels, of a Core Video image buffer.
- [`CVImageBufferGetEncodedSize(_:)`](cvimagebuffergetencodedsize(__)~44502e.md) — Returns the full encoded dimensions of a Core Video image buffer.
- [`CVImageBufferIsFlipped(_:)`](cvimagebufferisflipped(__)~eb6441.md) — Returns a Boolean value indicating whether the image is vertically flipped.
