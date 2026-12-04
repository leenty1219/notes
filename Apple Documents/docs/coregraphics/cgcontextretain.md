---
title: "CGContextRetain"
path: /documentation/coregraphics/cgcontextretain
url: https://developer.apple.com/documentation/coregraphics/cgcontextretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGContextRetain

*Function*

Increments the retain count of a graphics context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGContextRefCGContextRetain(CGContextRef c);
```

## Parameters

- `c`: The graphics context to retain.

## Return Value

The same graphics context you passed in as the `context` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except it does not cause an error if `c` is `NULL`.

## See Also

### Retaining and Releasing Graphics Contexts

- [`CGContextRelease`](cgcontextrelease.md) — Decrements the retain count of a graphics context.
