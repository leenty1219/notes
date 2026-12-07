---
title: "CVPixelBufferUnlockBaseAddress(_:_:)"
path: /documentation/corevideo/cvpixelbufferunlockbaseaddress(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferunlockbaseaddress(_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferUnlockBaseAddress(_:_:)

*Function*

Unlocks the base address of the pixel buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferUnlockBaseAddress(_ pixelBuffer: CVPixelBuffer, _ unlockFlags: CVPixelBufferLockFlags) -> CVReturn
```

## Parameters

- `pixelBuffer`: The pixel buffer whose base address you want to unlock.
- `unlockFlags`: The option you passed when you locked the buffer. Pass [`readOnly`](cvpixelbufferlockflags/readonly.md) if you locked the buffer for reading only, or pass no flags if you locked it for both reading and writing.

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

You must call the [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) function before accessing pixel data with the CPU, and call the [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md) function afterward. If you include the [`readOnly`](cvpixelbufferlockflags/readonly.md) value in the `lockFlags` parameter when locking the buffer, you must also include it when unlocking the buffer. Using the flag asymmetrically results in undefined behavior.

> **Important**
>
>  When accessing pixel data with the GPU, locking is not necessary and can impair performance.

## See Also

### Modifying Pixel Buffers

- [`CVPixelBufferFillExtendedPixels(_:)`](cvpixelbufferfillextendedpixels(__)~3d4379.md) — Fills the extended pixels of the pixel buffer.
- [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) — Locks the base address of the pixel buffer.
