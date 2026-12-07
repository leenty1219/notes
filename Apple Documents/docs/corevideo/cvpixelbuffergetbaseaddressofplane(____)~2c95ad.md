---
title: "CVPixelBufferGetBaseAddressOfPlane(_:_:)"
path: /documentation/corevideo/cvpixelbuffergetbaseaddressofplane(_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffergetbaseaddressofplane(_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferGetBaseAddressOfPlane(_:_:)

*Function*

Returns the base address of the plane at the specified plane index.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferGetBaseAddressOfPlane(_ pixelBuffer: CVPixelBuffer, _ planeIndex: Int) -> UnsafeMutableRawPointer?
```

## Parameters

- `pixelBuffer`: The pixel buffer containing the plane whose base address you want to obtain.
- `planeIndex`: The index of the plane.

## Return Value

The base address of the plane, or `NULL` for nonplanar pixel buffers.

## Discussion

Retrieving the base address for a pixel buffer requires that the buffer base address be locked using the [`CVPixelBufferLockBaseAddress(_:_:)`](cvpixelbufferlockbaseaddress(____)~9c2a7b.md) function.

## See Also

### Inspecting Pixel Buffers

- [`CVPixelBufferGetBaseAddress(_:)`](cvpixelbuffergetbaseaddress(__)~7c14d1.md) — Returns the base address of the pixel buffer.
- [`CVPixelBufferGetBytesPerRow(_:)`](cvpixelbuffergetbytesperrow(__)~246ff3.md) — Returns the number of bytes per row of the pixel buffer.
- [`CVPixelBufferGetBytesPerRowOfPlane(_:_:)`](cvpixelbuffergetbytesperrowofplane(____)~1d16cc.md) — Returns the number of bytes per row for a plane at the specified index in the pixel buffer.
- [`CVPixelBufferGetHeight(_:)`](cvpixelbuffergetheight(__)~63a597.md) — Returns the height of the pixel buffer.
- [`CVPixelBufferGetHeightOfPlane(_:_:)`](cvpixelbuffergetheightofplane(____)~2a3690.md) — Returns the height of the plane at planeIndex in the pixel buffer.
- [`CVPixelBufferGetWidth(_:)`](cvpixelbuffergetwidth(__)~5f7af5.md) — Returns the width of the pixel buffer.
- [`CVPixelBufferGetWidthOfPlane(_:_:)`](cvpixelbuffergetwidthofplane(____)~2d66d9.md) — Returns the width of the plane at a given index in the pixel buffer.
- [`CVPixelBufferIsPlanar(_:)`](cvpixelbufferisplanar(__)~314a2b.md) — Determines whether the pixel buffer is planar.
- [`CVPixelBufferGetPlaneCount(_:)`](cvpixelbuffergetplanecount(__)~e0a012.md) — Returns number of planes of the pixel buffer.
- [`CVPixelBufferGetDataSize(_:)`](cvpixelbuffergetdatasize(__)~d2d8c0.md) — Returns the data size for contiguous planes of the pixel buffer.
- [`CVPixelBufferGetPixelFormatType(_:)`](cvpixelbuffergetpixelformattype(__)~c379a4.md) — Returns the pixel format type of the pixel buffer.
- [`CVPixelBufferGetExtendedPixels(_:_:_:_:_:)`](cvpixelbuffergetextendedpixels(__________)~9e6ff4.md) — Returns the amount of extended pixel padding in the pixel buffer.
- [`CVPixelBufferGetIOSurface(_:)`](cvpixelbuffergetiosurface(__)~5adcd9.md) — Returns the IOSurface backing the pixel buffer, or `NULL` if it is not backed by an IOSurface.
- [`CVPixelBufferCreateResolvedAttributesDictionary(_:_:_:)`](cvpixelbuffercreateresolvedattributesdictionary(______)~a8d402.md) — Resolves an array of `CFDictionary` objects describing various pixel buffer attributes into a single dictionary.
- [`CVPixelBufferIsCompatibleWithAttributes(_:_:)`](cvpixelbufferiscompatiblewithattributes(____)~96a4bc.md)
