---
title: "CVPixelFormatDescription.PixelLayout"
path: /documentation/corevideo/cvpixelformatdescription/pixellayout
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/pixellayout
kind: struct
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CVPixelFormatDescription.PixelLayout

*Structure*

Defines pixel layout of a buffer plane or the entire buffer if the format is non-planar.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct PixelLayout
```

## Overview

Note: The value of [`fillExtendedPixels`](pixellayout/fillextendedpixels.md) property is ignored when comparing two pixel layouts for equality.

## Topics

### Initializers

- [`init(blockSize:bitsPerBlock:bitsPerComponent:blockAlignment:subsampling:blackBlock:fillExtendedPixels:cgBitmapInfo:)`](pixellayout/init(blocksize_bitsperblock_bitspercomponent_blockalignment_subsampling_blackblock_fillextendedpixels_cgbitmapinfo_)~74a60d.md)

### Instance Properties

- [`bitsPerBlock`](pixellayout/bitsperblock.md) — Number of bits per pixel. If [`blockSize`](pixellayout/blocksize.md) is greater than (1, 1) then this represents bits per block.
- [`bitsPerComponent`](pixellayout/bitspercomponent.md) — The logical bit depth of each component of the plane.
- [`blackBlock`](pixellayout/blackblock.md) — The bit pattern for a block of black pixels.  If absent, black is assumed to be all zeros. Otherwise, this should be [`bitsPerBlock`](pixellayout/bitsperblock.md) bits long. If bitsPerBlock is less than a byte, repeat the bit pattern for...
- [`blockAlignment`](pixellayout/blockalignment.md) — Alignment requirements on block multiples. v210 would be (8, 1) here for the horizontal case, to match the standard v210 row alignment value of 48.
- [`blockSize`](pixellayout/blocksize.md) — Used to assist with allocating memory for pixel formats that don’t have an integer value for bytes per pixel. Block width/height is essentially the width/height in pixels of the smallest “byte addressable” group of pixels. This works in ...
- [`cgBitmapInfo`](pixellayout/cgbitmapinfo.md) — CoreGraphics bitmap info used for CG compatibility.
- [`fillExtendedPixels`](pixellayout/fillextendedpixels.md) — Callback which can replicate edge pixels to the extended pixels.
- [`subsampling`](pixellayout/subsampling.md) — Pixel subsampling for this plane.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
