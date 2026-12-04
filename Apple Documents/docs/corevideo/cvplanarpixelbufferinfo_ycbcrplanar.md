---
title: "CVPlanarPixelBufferInfo_YCbCrPlanar"
path: /documentation/corevideo/cvplanarpixelbufferinfo_ycbcrplanar
url: https://developer.apple.com/documentation/corevideo/cvplanarpixelbufferinfo_ycbcrplanar
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPlanarPixelBufferInfo_YCbCrPlanar

*Structure*

A structure for describing YCbCr planar buffers.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVPlanarPixelBufferInfo_YCbCrPlanar
```

## Topics

### Initializers

- [`init()`](cvplanarpixelbufferinfo_ycbcrplanar/init().md)
- [`init(componentInfoY:componentInfoCb:componentInfoCr:)`](cvplanarpixelbufferinfo_ycbcrplanar/init(componentinfoy_componentinfocb_componentinfocr_)~74705f.md)

### Properties

- [`componentInfoCb`](cvplanarpixelbufferinfo_ycbcrplanar/componentinfocb.md) — A [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) structure containing information on the Cb component of the buffer.
- [`componentInfoCr`](cvplanarpixelbufferinfo_ycbcrplanar/componentinfocr.md) — A [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) structure containing information on the Cr component of the buffer.
- [`componentInfoY`](cvplanarpixelbufferinfo_ycbcrplanar/componentinfoy.md) — A [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) structure containing information on the Y component of the buffer.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CVPixelBuffer`](cvpixelbuffer.md) — A reference to a Core Video pixel buffer object.
- [`CVPixelBufferLockFlags`](cvpixelbufferlockflags.md) — The flags to pass to [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) and [`CVPixelBufferUnlockBaseAddress(_:_:)`](cvpixelbufferunlockbaseaddress(____)~98a37c.md).
- [`CVPlanarComponentInfo`](cvplanarcomponentinfo.md) — A structure for describing planar components.
- [`CVPlanarPixelBufferInfo`](cvplanarpixelbufferinfo.md) — A structure for describing planar buffers.
- [`CVPlanarPixelBufferInfo_YCbCrBiPlanar`](cvplanarpixelbufferinfo_ycbcrbiplanar.md) — A structure for describing YCbCr biplanar buffers.
