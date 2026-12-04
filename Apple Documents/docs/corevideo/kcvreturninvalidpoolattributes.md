---
title: "kCVReturnInvalidPoolAttributes"
path: /documentation/corevideo/kcvreturninvalidpoolattributes
url: https://developer.apple.com/documentation/corevideo/kcvreturninvalidpoolattributes
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# kCVReturnInvalidPoolAttributes

*Global Variable*

A buffer pool cannot be created with the specified attributes.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
var kCVReturnInvalidPoolAttributes: CVReturn { get }
```

## See Also

### Buffer Pool

- [`kCVReturnRetry`](kcvreturnretry.md) — A scan hasn’t completely traversed the `CVBufferPool` due to a concurrent operation.
- [`kCVReturnPoolAllocationFailed`](kcvreturnpoolallocationfailed.md) — Allocation for a buffer pool failed, most likely due to a lack of resources. Check to make sure your parameters are in range.
- [`kCVReturnWouldExceedAllocationThreshold`](kcvreturnwouldexceedallocationthreshold.md) — Allocation for a pixel buffer failed because the threshold value set for the [`kCVPixelBufferPoolAllocationThresholdKey`](kcvpixelbufferpoolallocationthresholdkey.md) key in the [`CVPixelBufferPoolCreatePixelBufferWithAuxAttributes(_:_:_...
