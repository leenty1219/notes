---
title: "CVPixelBufferRelease"
path: /documentation/corevideo/cvpixelbufferrelease
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferrelease
kind: func
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CVPixelBufferRelease

*Function*

Releases a pixel buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
extern void CVPixelBufferRelease(CVPixelBufferRef texture);
```

## Parameters

- `texture`: The pixel buffer that you want to release.

## Discussion

This function is equivalent to `CFRelease`, but is `NULL` safe.

## See Also

### Retaining and Releasing Pixel Buffers

- [`CVPixelBufferRetain`](cvpixelbufferretain.md) — Retains a pixel buffer.
