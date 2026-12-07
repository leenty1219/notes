---
title: "CVPixelBufferPoolCreate(_:_:_:_:)"
path: /documentation/corevideo/cvpixelbufferpoolcreate(_:_:_:_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolcreate(_:_:_:_:)
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolCreate(_:_:_:_:)

*Function*

Creates a pixel buffer pool using the allocator and attributes that you specify.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CVPixelBufferPoolCreate(_ allocator: CFAllocator?, _ poolAttributes: CFDictionary?, _ pixelBufferAttributes: CFDictionary?, _ poolOut: UnsafeMutablePointer<CVPixelBufferPool?>) -> CVReturn
```

## Parameters

- `allocator`: The allocator to use for creating the buffer pool. Pass [`kCFAllocatorDefault`](../corefoundation/kcfallocatordefault.md) to use the default allocator. See [Predefined Allocators](../corefoundation/predefined-allocators.md) for additional values you can use.
- `poolAttributes`: A Core Foundation dictionary that contains the attributes for the pixel buffer pool. See the Constants topic group below for possible values.
- `pixelBufferAttributes`: An optional dictionary that contains the attributes to use to create new pixel buffers within the pool. See [Pixel Buffer Attribute Keys](pixel-buffer-attribute-keys.md) for possible values.
- `poolOut`: On output, the newly created pixel buffer pool.

## Return Value

A Core Video result code. See [Result Codes](result-codes.md) for possible values.

## Discussion

Use [`CVPixelBufferPoolRelease`](cvpixelbufferpoolrelease.md) to release ownership of the `poolOut` object when you’re done with it.

## See Also

### Creating pools

- [`CVPixelBufferPoolCreatePixelBuffer(_:_:_:)`](cvpixelbufferpoolcreatepixelbuffer(______)~af634f.md) — Creates a pixel buffer from a pixel buffer pool, using the allocator that you specify.
- [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)`](cvpixelbufferpoolcreatepixelbufferwithauxattributes(________)~3de7f1.md) — Creates a new pixel buffer with auxiliary attributes from the pool.
