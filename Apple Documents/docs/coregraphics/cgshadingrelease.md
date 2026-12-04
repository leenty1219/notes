---
title: "CGShadingRelease"
path: /documentation/coregraphics/cgshadingrelease
url: https://developer.apple.com/documentation/coregraphics/cgshadingrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGShadingRelease

*Function*

Decrements the retain count of a shading object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGShadingRelease(CGShadingRef shading);
```

## Parameters

- `shading`: The shading object to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `shading` parameter is `NULL`.

## See Also

### Retaining and Releasing Shading Objects

- [`CGShadingRetain`](cgshadingretain.md) — Increments the retain count of a shading object.
