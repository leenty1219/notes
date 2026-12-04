---
title: "kCVPixelBufferIOSurfaceOpenGLTextureCompatibilityKey"
path: /documentation/corevideo/kcvpixelbufferiosurfaceopengltexturecompatibilitykey
url: https://developer.apple.com/documentation/corevideo/kcvpixelbufferiosurfaceopengltexturecompatibilitykey
kind: var
module: Core Video
platforms: "macOS 10.6+"
---

# kCVPixelBufferIOSurfaceOpenGLTextureCompatibilityKey

*Global Variable*

A key to a Boolean value that indicates whether OpenGL can create a valid texture object from the IOSurface-backed pixel buffer.

**Availability:** macOS 10.6+

```swift
let kCVPixelBufferIOSurfaceOpenGLTextureCompatibilityKey: CFString
```

## See Also

### Constants

- [`kCVPixelBufferMemoryAllocatorKey`](kcvpixelbuffermemoryallocatorkey.md) — A key to the allocator that the system uses to create the pixel buffer.
- [`kCVPixelBufferPixelFormatTypeKey`](kcvpixelbufferpixelformattypekey.md) — A key to one or more pixel buffer format types.
- [`kCVPixelBufferWidthKey`](kcvpixelbufferwidthkey.md) — A key to the width of the pixel buffer.
- [`kCVPixelBufferHeightKey`](kcvpixelbufferheightkey.md) — A key to the height of the pixel buffer.
- [`kCVPixelBufferExtendedPixelsLeftKey`](kcvpixelbufferextendedpixelsleftkey.md) — A key to the number of pixels padding the left of the image.
- [`kCVPixelBufferExtendedPixelsTopKey`](kcvpixelbufferextendedpixelstopkey.md) — A key to the number of pixels padding the top of the image.
- [`kCVPixelBufferExtendedPixelsRightKey`](kcvpixelbufferextendedpixelsrightkey.md) — A key to the number of pixels padding the right of the image.
- [`kCVPixelBufferExtendedPixelsBottomKey`](kcvpixelbufferextendedpixelsbottomkey.md) — A key to the number of pixels padding the bottom of the image.
- [`kCVPixelBufferBytesPerRowAlignmentKey`](kcvpixelbufferbytesperrowalignmentkey.md) — A key to a number that specifies the alignment of number of bytes per row in the pixel buffer.
- [`kCVPixelBufferCGBitmapContextCompatibilityKey`](kcvpixelbuffercgbitmapcontextcompatibilitykey.md) — A key to a Boolean value that indicates whether the pixel buffer is compatible with Core Graphics bitmap contexts.
- [`kCVPixelBufferCGImageCompatibilityKey`](kcvpixelbuffercgimagecompatibilitykey.md) — A key to a Boolean value that indicates whether the pixel buffer is compatible with Core Graphics bitmap image types.
- [`kCVPixelBufferOpenGLCompatibilityKey`](kcvpixelbufferopenglcompatibilitykey.md) — A key to a Boolean value that indicates whether the pixel buffer is compatible with OpenGL contexts.
- [`kCVPixelBufferPlaneAlignmentKey`](kcvpixelbufferplanealignmentkey.md) — A key to a number that specifies the alignment of the planes in the pixel buffer.
- [`kCVPixelBufferIOSurfacePropertiesKey`](kcvpixelbufferiosurfacepropertieskey.md) — A key to the dictionary containing optional properties for the IOSurface framework.
- [`kCVPixelBufferOpenGLESCompatibilityKey`](kcvpixelbufferopenglescompatibilitykey.md) — A key to a Boolean value that indicates whether the pixel buffer is compatible with OpenGL ES contexts.
