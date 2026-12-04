---
title: "CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)"
path: /documentation/corevideo/cvpixelbuffercreatewithplanarbytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffercreatewithplanarbytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferCreateWithPlanarBytes(_:_:_:_:_:_:_:_:_:_:_:_:_:_:_:)

*Function*

Creates a single pixel buffer in planar format for a given size and pixel format containing data specified by a memory location.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferCreateWithPlanarBytes(_ allocator: CFAllocator?, _ width: Int, _ height: Int, _ pixelFormatType: OSType, _ dataPtr: UnsafeMutableRawPointer?, _ dataSize: Int, _ numberOfPlanes: Int, _ planeBaseAddress: UnsafeMutablePointer<UnsafeMutableRawPointer?>, _ planeWidth: UnsafeMutablePointer<Int>, _ planeHeight: UnsafeMutablePointer<Int>, _ planeBytesPerRow: UnsafeMutablePointer<Int>, _ releaseCallback: CVPixelBufferReleasePlanarBytesCallback?, _ releaseRefCon: UnsafeMutableRawPointer?, _ pixelBufferAttributes: CFDictionary?, _ pixelBufferOut: UnsafeMutablePointer<CVPixelBuffer?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for creating the buffer pool. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) for the `allocator` parameter to use the default allocator. See [Predefined Allocators](../corefoundation/predefined-allocators.md) for additional values you can use.
- `width`: The width of the pixel buffer, in pixels.
- `height`: The height of the pixel buffer, in pixels.
- `pixelFormatType`: The pixel format identified by its respective four-character code (type `OSType`).
- `dataPtr`: A pointer to a plane descriptor block if applicable, or `NULL` if it is not.
- `dataSize`: The size of the memory if the planes are contiguous, or `NULL` if it is not.
- `numberOfPlanes`: The number of planes.
- `planeBaseAddress`: The array of base addresses for the planes.
- `planeWidth`: The array of plane widths.
- `planeHeight`: The array of plane heights.
- `planeBytesPerRow`: The array of plane bytes-per-row values.
- `releaseCallback`: The callback function that gets called when the pixel buffer is destroyed. This callback allows the owner of the pixels to free the memory. See [`CVPixelBufferReleaseBytesCallback`](cvpixelbufferreleasebytescallback.md) for more information.
- `releaseRefCon`: A pointer to user data identifying the pixel buffer. This value is passed to your pixel buffer release callback.
- `pixelBufferAttributes`: A dictionary with additional attributes for a a pixel buffer. This parameter is optional. See [Pixel Buffer Attribute Keys](pixel-buffer-attribute-keys.md) for more details.
- `pixelBufferOut`: On output, the newly created pixel buffer. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Return Value

A Core Video result code. See [Result Codes](result-codes.md) for possible values.

## Discussion

Some of the parameters specified in this call override equivalent pixel buffer attributes. For example, if you define the `kCVPixelBufferWidth` and `kCVPixelBufferHeight` keys in the pixel buffer attributes parameter (`pixelBufferAttributes`), these values are overridden by the `width` and `height` parameters.

## See Also

### Creating pixel buffers

- [`CVPixelBufferCreate(_:_:_:_:_:_:)`](cvpixelbuffercreate(____________)~556ebf.md) — Creates a single pixel buffer for a given size and pixel format.
- [`CVPixelBufferCreateWithBytes(_:_:_:_:_:_:_:_:_:_:)`](cvpixelbuffercreatewithbytes(____________________)~1a5619.md) — Creates a pixel buffer for a given size and pixel format containing data specified by a memory location.
- [`CVPixelBufferCreateWithIOSurface(_:_:_:_:)`](cvpixelbuffercreatewithiosurface(________)~9103fb.md) — Creates a single pixel buffer for the IO surface that you specify.
