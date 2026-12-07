---
title: "CVPlanarComponentInfo"
path: /documentation/corevideo/cvplanarcomponentinfo
url: https://developer.apple.com/documentation/corevideo/cvplanarcomponentinfo
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPlanarComponentInfo

*Structure*

A structure for describing planar components.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVPlanarComponentInfo
```

## Overview

Depending on how they were created, planar pixel buffers may or may not have this descriptor at their base address. For this reason, you should use [`CVPixelBufferGetBaseAddressOfPlane(_:_:)`](cvpixelbuffergetbaseaddressofplane(____)~2c95ad.md) and [`CVPixelBufferGetBytesPerRowOfPlane(_:_:)`](cvpixelbuffergetbytesperrowofplane(____)~1d16cc.md) to get information about a planar pixel buffer.

## Topics

### Initializers

- [`init()`](cvplanarcomponentinfo/init().md)
- [`init(offset:rowBytes:)`](cvplanarcomponentinfo/init(offset_rowbytes_)~868ebf.md)

### Properties

- [`offset`](cvplanarcomponentinfo/offset.md) — The offset from the main base address to the base address of this plane. (big-endian)
- [`rowBytes`](cvplanarcomponentinfo/rowbytes.md) — The number of bytes per row of this plane. (big-endian)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelBuffer`](cvpixelbuffer.md) — A reference to a Core Video pixel buffer object.
- [`CVPixelBufferLockFlags`](cvpixelbufferlockflags.md) — The flags to pass to [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) and [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md).
- [`CVPlanarPixelBufferInfo`](cvplanarpixelbufferinfo.md) — A structure for describing planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrPlanar`](cvplanarpixelbufferinfo_ycbcrplanar.md) — A structure for describing YCbCr planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrBiPlanar`](cvplanarpixelbufferinfo_ycbcrbiplanar.md) — A structure for describing YCbCr biplanar buffers.
