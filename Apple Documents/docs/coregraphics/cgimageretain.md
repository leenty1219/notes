---
title: "CGImageRetain"
path: /documentation/coregraphics/cgimageretain
url: https://developer.apple.com/documentation/coregraphics/cgimageretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGImageRetain

*Function*

Increments the retain count of a bitmap image.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGImageRefCGImageRetain(CGImageRef image);
```

## Parameters

- `image`: The image to retain.

## Return Value

The same image you passed in as the `image` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `image` parameter is `NULL`.

## See Also

### Retaining and releasing images

- [`CGImageRelease`](cgimagerelease.md) — Decrements the retain count of a bitmap image.
