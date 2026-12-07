---
title: "CVPixelBufferPoolRelease"
path: /documentation/corevideo/cvpixelbufferpoolrelease
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpoolrelease
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferPoolRelease

*Function*

Releases a pixel buffer pool.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern void CVPixelBufferPoolRelease(CVPixelBufferPoolRef pixelBufferPool);
```

## Parameters

- `pixelBufferPool`: The pixel buffer pool that you want to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except it’s `NULL` safe.

## See Also

### Retaining and releasing pools

- [`CVPixelBufferPoolRetain`](cvpixelbufferpoolretain.md) — Retains the pixel buffer pool that you specify.
