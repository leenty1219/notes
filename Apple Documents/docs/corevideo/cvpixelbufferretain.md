---
title: "CVPixelBufferRetain"
path: /documentation/corevideo/cvpixelbufferretain
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferretain
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferRetain

*Function*

Retains a pixel buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern CVPixelBufferRefCVPixelBufferRetain(CVPixelBufferRef texture);
```

## Parameters

- `texture`: The pixel buffer that you want to retain.

## Return Value

For convenience, the same pixel buffer you want to retain.

## Discussion

This function is equivalent to `CFRetain`, but is `NULL` safe.

## See Also

### Retaining and Releasing Pixel Buffers

- [`CVPixelBufferRelease`](cvpixelbufferrelease.md) — Releases a pixel buffer.
