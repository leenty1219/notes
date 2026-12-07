---
title: "kCVReturnPoolAllocationFailed"
path: /documentation/corevideo/kcvreturnpoolallocationfailed
url: https://developer.apple.com/documentation/corevideo/kcvreturnpoolallocationfailed
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnPoolAllocationFailed

*Global Variable*

Allocation for a buffer pool failed, most likely due to a lack of resources. Check to make sure your parameters are in range.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnPoolAllocationFailed: CVReturn { get }
```

## See Also

### Buffer Pool

- [`kCVReturnRetry`](kcvreturnretry.md) — A scan hasn’t completely traversed the `CVBufferPool` due to a concurrent operation.
- [`kCVReturnInvalidPoolAttributes`](kcvreturninvalidpoolattributes.md) — A buffer pool cannot be created with the specified attributes.
- [`kCVReturnWouldExceedAllocationThreshold`](kcvreturnwouldexceedallocationthreshold.md) — Allocation for a pixel buffer failed because the threshold value set for the [`kCVPixelBufferPoolAllocationThresholdKey`](kcvpixelbufferpoolallocationthresholdkey.md) key in the [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_...
