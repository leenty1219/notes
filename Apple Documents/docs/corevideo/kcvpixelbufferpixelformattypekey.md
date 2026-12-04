---
title: "kCVPixelBufferPixelFormatTypeKey"
path: /documentation/corevideo/kcvpixelbufferpixelformattypekey
url: https://developer.apple.com/documentation/corevideo/kcvpixelbufferpixelformattypekey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVPixelBufferPixelFormatTypeKey

*Global Variable*

A key to one or more pixel buffer format types.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
let kCVPixelBufferPixelFormatTypeKey: CFString
```

## Discussion

The value for this key is either a single [`CFNumber`](../corefoundation/cfnumber.md) value or a [`CFArray`](../corefoundation/cfarray.md) containing multiple [`CFNumber`](../corefoundation/cfnumber.md) values.

## See Also

### Constants

- [`kCVPixelBufferMemoryAllocatorKey`](kcvpixelbuffermemoryallocatorkey.md) — A key to the allocator that the system uses to create the pixel buffer.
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
- [`kCVPixelBufferMetalCompatibilityKey`](kcvpixelbuffermetalcompatibilitykey.md) — A key to a Boolean value that indicates whether the pixel buffer is compatible with the Metal framework.
