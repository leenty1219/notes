---
title: "CVPixelBufferFillExtendedPixels(_:)"
path: /documentation/corevideo/cvpixelbufferfillextendedpixels(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferfillextendedpixels(_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferFillExtendedPixels(_:)

*Function*

Fills the extended pixels of the pixel buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferFillExtendedPixels(_ pixelBuffer: CVPixelBuffer) -> CVReturn
```

## Parameters

- `pixelBuffer`: The pixel buffer whose extended pixels you want to fill.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

This function replicates edge pixels to fill the entire extended region of the image.

## See Also

### Modifying Pixel Buffers

- [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) — Locks the base address of the pixel buffer.
- [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md) — Unlocks the base address of the pixel buffer.
