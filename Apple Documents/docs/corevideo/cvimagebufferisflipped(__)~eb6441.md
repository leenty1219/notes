---
title: "CVImageBufferIsFlipped(_:)"
path: /documentation/corevideo/cvimagebufferisflipped(_:)
url: https://developer.apple.com/documentation/corevideo/cvimagebufferisflipped(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVImageBufferIsFlipped(_:)

*Function*

Returns a Boolean value indicating whether the image is vertically flipped.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVImageBufferIsFlipped(_ imageBuffer: CVImageBuffer) -> Bool
```

## Parameters

- `imageBuffer`: An image buffer.

## Return Value

Returns [`true`](../swift/true.md) if `{0,0}` represents the upper left of the image, or [`false`](../swift/false.md) if `{0,0}` represents the lower left of the image.

## See Also

### Inspecting image buffers

- [`CVImageBufferGetCleanRect(_:)`](cvimagebuffergetcleanrect(__)~a60ab1.md) — Returns the source rectangle of a Core Video image buffer that represents the clean aperture of the buffer in encoded pixels.
- [`CVImageBufferGetColorSpace(_:)`](cvimagebuffergetcolorspace(__)~86edc6.md) — Returns the color space of a Core Video image buffer.
- [`CVImageBufferGetDisplaySize(_:)`](cvimagebuffergetdisplaysize(__)~800e6e.md) — Returns the nominal output display size, in square pixels, of a Core Video image buffer.
- [`CVImageBufferGetEncodedSize(_:)`](cvimagebuffergetencodedsize(__)~44502e.md) — Returns the full encoded dimensions of a Core Video image buffer.
