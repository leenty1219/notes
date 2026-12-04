---
title: "newPixelBuffer()"
path: /documentation/avfoundation/avvideocompositionrendercontext/newpixelbuffer()
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionrendercontext/newpixelbuffer()
kind: method
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# newPixelBuffer()

*Instance Method*

Returns a pixel buffer to use for rendering.

**Availability:** iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func newPixelBuffer() -> CVPixelBuffer?
```

## Return Value

A [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md) to use for rendering.

## Discussion

The buffer’s [`kCVImageBufferCleanApertureKey`](../../corevideo/kcvimagebuffercleanaperturekey.md) and [`kCVImageBufferPixelAspectRatioKey`](../../corevideo/kcvimagebufferpixelaspectratiokey.md) attachments are set to match the current composition processor properties. You’re responsible for calling [`CVBufferRelease`](../../corevideo/cvbufferrelease.md) on the pixel buffer.

## See Also

### Creating the pixel buffer

- [`makeMutablePixelBuffer()`](makemutablepixelbuffer().md) — Vends a CVMutablePixelBuffer to use for rendering. The buffer will have its kCVImageBufferCleanApertureKey and kCVImageBufferPixelAspectRatioKey attachments set to match the current composition processor properties.
