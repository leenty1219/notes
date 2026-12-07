---
title: "kCVPixelBufferPoolAllocationThresholdKey"
path: /documentation/corevideo/kcvpixelbufferpoolallocationthresholdkey
url: https://developer.apple.com/documentation/corevideo/kcvpixelbufferpoolallocationthresholdkey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVPixelBufferPoolAllocationThresholdKey

*Global Variable*

The key that limits the number of pixel buffers the pool allocates.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVPixelBufferPoolAllocationThresholdKey: CFString
```

## Discussion

Include this key in the auxiliary attributes dictionary you pass to [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)`](cvpixelbufferpoolcreatepixelbufferwithauxattributes(________)~3de7f1.md).

The value for this key specifies that the system shouldn’t allocate a new pixel buffer if the pool already holds at least the specified number of allocated pixel buffers. This key doesn’t prevent the system from recycling allocated buffers. If this key causes [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_:_:)`](cvpixelbufferpoolcreatepixelbufferwithauxattributes(________)~3de7f1.md) to fail, it returns the [`kCVReturnWouldExceedAllocationThreshold`](kcvreturnwouldexceedallocationthreshold.md) result code.

## See Also

### Constants

- [`kCVPixelBufferPoolMinimumBufferCountKey`](kcvpixelbufferpoolminimumbuffercountkey.md) — The key that sets the minimum number of pixel buffers in the pool.
- [`kCVPixelBufferPoolMaximumBufferAgeKey`](kcvpixelbufferpoolmaximumbufferagekey.md) — The key that sets how long the pool keeps an unused buffer before it ages out.
