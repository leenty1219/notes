---
title: "kCVPixelBufferPoolMinimumBufferCountKey"
path: /documentation/corevideo/kcvpixelbufferpoolminimumbuffercountkey
url: https://developer.apple.com/documentation/corevideo/kcvpixelbufferpoolminimumbuffercountkey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVPixelBufferPoolMinimumBufferCountKey

*Global Variable*

The key that sets the minimum number of pixel buffers in the pool.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVPixelBufferPoolMinimumBufferCountKey: CFString
```

## Discussion

Include this key in the pool attributes dictionary you pass to [`CVPixelBufferPoolCreate(_:_:_:_:)`](cvpixelbufferpoolcreate(________)~dccc33.md).

## See Also

### Constants

- [`kCVPixelBufferPoolMaximumBufferAgeKey`](kcvpixelbufferpoolmaximumbufferagekey.md) — The key that sets how long the pool keeps an unused buffer before it ages out.
- [`kCVPixelBufferPoolAllocationThresholdKey`](kcvpixelbufferpoolallocationthresholdkey.md) — The key that limits the number of pixel buffers the pool allocates.
