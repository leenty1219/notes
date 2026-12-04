---
title: "CVFillExtendedPixelsCallBackData"
path: /documentation/corevideo/cvfillextendedpixelscallbackdata
url: https://developer.apple.com/documentation/corevideo/cvfillextendedpixelscallbackdata
kind: struct
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVFillExtendedPixelsCallBackData

*Structure*

A structure for holding information that describes a custom extended pixel fill algorithm.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
struct CVFillExtendedPixelsCallBackData
```

## Overview

You must fill out this structure and store it as part of your pixel format description Core Foundation dictionary (key: `kCVPixelFormatFillExtendedPixelsCallback`, type: `CFData`). However, if your custom pixel format never needs the functionality of [`CVPixelBufferFillExtendedPixels(_:)`](cvpixelbufferfillextendedpixels(__)~3d4379.md), you don’t need to add this key or implement the associated callback.

For more information about defining a custom pixel format, see [Pixel Format Description Keys](pixel-format-description-keys.md).

## Topics

### Initializers

- [`init()`](cvfillextendedpixelscallbackdata/init().md)
- [`init(version:fillCallBack:refCon:)`](cvfillextendedpixelscallbackdata/init(version_fillcallback_refcon_)~da76ed.md)

### Properties

- [`fillCallBack`](cvfillextendedpixelscallbackdata/fillcallback.md)
- [`refCon`](cvfillextendedpixelscallbackdata/refcon.md) — A pointer to application-defined data that is passed to your custom pixel fill function.
- [`version`](cvfillextendedpixelscallbackdata/version.md) — The version of this fill algorithm.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)

## See Also

### Data Types

- [`CVPixelFormatDescription`](cvpixelformatdescription.md) — Defines a pixel format which can be used to create custom pixel buffer types.
- [`CVPixelFormatType`](cvpixelformattype.md) — Identifier for a pixel format type
- [`CVSenselSitingOffsets`](cvsenselsitingoffsets.md) — Siting offsets, relative to pixel center, of individual sensels/components constituting each pixel.
- [`CVSenselArrayPattern`](cvsenselarraypattern.md) — Pattern indicating sensel arrangement.
