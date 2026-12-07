---
title: "CVPixelBufferCreateResolvedAttributesDictionary(_:_:_:)"
path: /documentation/corevideo/cvpixelbuffercreateresolvedattributesdictionary(_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffercreateresolvedattributesdictionary(_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferCreateResolvedAttributesDictionary(_:_:_:)

*Function*

Resolves an array of `CFDictionary` objects describing various pixel buffer attributes into a single dictionary.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferCreateResolvedAttributesDictionary(_ allocator: CFAllocator?, _ attributes: CFArray?, _ resolvedDictionaryOut: UnsafeMutablePointer<CFDictionary?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use to create the pixel buffer. Pass `NULL` to specify the default allocator.
- `attributes`: An array of Core Foundation dictionaries containing pixel buffer attribute key-value pairs.
- `resolvedDictionaryOut`: On output, the consolidated dictionary. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A Core Video result code. See [Core Video Constants](core-video-constants.md) for possible values.

## Discussion

This call is useful when you need to resolve requirements between several potential clients of a buffer.

If two or more dictionaries contain the same key but different values, this function adjusts values where possible so that the output dictionary contains a mutually compatible set of values. For example, if the `attributes` parameter contains dictionaries whose bytes-per-row attributes differ, the `rowBytes` value in the output dictionary is the least common multiple of the input values.

Some mismatched attributes cannot be resolved. Calling this function results in an error if the widths, heights, pixel format allocators, or callbacks in the input dictionaries do not match.

## See Also

### Inspecting Pixel Buffers

- [`CVPixelBufferGetBaseAddress(_:)`](cvpixelbuffergetbaseaddress(__)~7c14d1.md) — Returns the base address of the pixel buffer.
- [`CVPixelBufferGetBaseAddressOfPlane(_:_:)`](cvpixelbuffergetbaseaddressofplane(____)~2c95ad.md) — Returns the base address of the plane at the specified plane index.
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
- [`CVPixelBufferIsCompatibleWithAttributes(_:_:)`](cvpixelbufferiscompatiblewithattributes(____)~96a4bc.md)
