---
title: "CGGradientRelease"
path: /documentation/coregraphics/cggradientrelease
url: https://developer.apple.com/documentation/coregraphics/cggradientrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGGradientRelease

*Function*

Decrements the retain count of a CGGradient object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGGradientRelease(CGGradientRef gradient);
```

## Parameters

- `gradient`: The gradient object to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `gradient` parameter is `NULL`.

## See Also

### Retaining and Releasing a Gradient

- [`CGGradientRetain`](cggradientretain.md) — Increments the retain count of a CGGradient object.
