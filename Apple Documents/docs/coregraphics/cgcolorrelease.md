---
title: "CGColorRelease"
path: /documentation/coregraphics/cgcolorrelease
url: https://developer.apple.com/documentation/coregraphics/cgcolorrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorRelease

*Function*

Decrements the retain count of a color.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGColorRelease(CGColorRef color);
```

## Parameters

- `color`: The color to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `color` parameter is `NULL`.

## See Also

### Retaining and Releasing Color Objects

- [`CGColorRetain`](cgcolorretain.md) — Increments the retain count of a color.
