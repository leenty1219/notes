---
title: "CGContextRelease"
path: /documentation/coregraphics/cgcontextrelease
url: https://developer.apple.com/documentation/coregraphics/cgcontextrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextRelease

*Function*

Decrements the retain count of a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGContextRelease(CGContextRef c);
```

## Parameters

- `c`: The graphics context to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except it does not cause an error if `c` is `NULL`.

## See Also

### Retaining and Releasing Graphics Contexts

- [`CGContextRetain`](cgcontextretain.md) — Increments the retain count of a graphics context.
