---
title: "CGImageRelease"
path: /documentation/coregraphics/cgimagerelease
url: https://developer.apple.com/documentation/coregraphics/cgimagerelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGImageRelease

*Function*

Decrements the retain count of a bitmap image.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGImageRelease(CGImageRef image);
```

## Parameters

- `image`: The image to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `image` parameter is `NULL`.

## See Also

### Retaining and releasing images

- [`CGImageRetain`](cgimageretain.md) — Increments the retain count of a bitmap image.
