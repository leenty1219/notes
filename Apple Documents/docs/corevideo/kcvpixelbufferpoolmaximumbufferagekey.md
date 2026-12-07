---
title: "kCVPixelBufferPoolMaximumBufferAgeKey"
path: /documentation/corevideo/kcvpixelbufferpoolmaximumbufferagekey
url: https://developer.apple.com/documentation/corevideo/kcvpixelbufferpoolmaximumbufferagekey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVPixelBufferPoolMaximumBufferAgeKey

*Global Variable*

The key that sets how long the pool keeps an unused buffer before it ages out.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVPixelBufferPoolMaximumBufferAgeKey: CFString
```

## Discussion

Include this key in the pool attributes dictionary you pass to [`CVPixelBufferPoolCreate(_:_:_:_:)`](cvpixelbufferpoolcreate(________)~dccc33.md).

By default, buffers age out after one second. Set an age of zero to turn off the age-out mechanism.

## See Also

### Constants

- [`kCVPixelBufferPoolMinimumBufferCountKey`](kcvpixelbufferpoolminimumbuffercountkey.md) — The key that sets the minimum number of pixel buffers in the pool.
- [`kCVPixelBufferPoolAllocationThresholdKey`](kcvpixelbufferpoolallocationthresholdkey.md) — The key that limits the number of pixel buffers the pool allocates.
