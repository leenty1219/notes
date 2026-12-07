---
title: "CVPixelBufferPoolRetain"
path: /documentation/corevideo/cvpixelbufferpoolretain
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolretain
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolRetain

*Function*

Retains the pixel buffer pool that you specify.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern CVPixelBufferPoolRefCVPixelBufferPoolRetain(CVPixelBufferPoolRef pixelBufferPool);
```

## Parameters

- `pixelBufferPool`: The pixel buffer pool that you want to retain.

## Return Value

The same pixel buffer pool that you specified.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except it’s `NULL` safe.

## See Also

### Retaining and releasing pools

- [`CVPixelBufferPoolRelease`](cvpixelbufferpoolrelease.md) — Releases a pixel buffer pool.
