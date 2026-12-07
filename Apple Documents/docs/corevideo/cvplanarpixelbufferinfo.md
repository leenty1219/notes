---
title: "CVPlanarPixelBufferInfo"
path: /documentation/corevideo/cvplanarpixelbufferinfo
url: https://developer.apple.com/documentation/corevideo/cvplanarpixelbufferinfo
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPlanarPixelBufferInfo

*Structure*

A structure for describing planar buffers.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVPlanarPixelBufferInfo
```

## Topics

### Initializers

- [`init()`](cvplanarpixelbufferinfo/init().md)
- [`init(componentInfo:)`](cvplanarpixelbufferinfo/init(componentinfo_)~ac627e.md)

### Properties

- [`componentInfo`](cvplanarpixelbufferinfo/componentinfo.md) — An array containing a [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) structure for each plane of the buffer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelBuffer`](cvpixelbuffer.md) — A reference to a Core Video pixel buffer object.
- [`CVPixelBufferLockFlags`](cvpixelbufferlockflags.md) — The flags to pass to [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) and [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md).
- [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) — A structure for describing planar components.
- [`CVPlanarPixelBufferInfo_YCbCrPlanar`](cvplanarpixelbufferinfo_ycbcrplanar.md) — A structure for describing YCbCr planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrBiPlanar`](cvplanarpixelbufferinfo_ycbcrbiplanar.md) — A structure for describing YCbCr biplanar buffers.
