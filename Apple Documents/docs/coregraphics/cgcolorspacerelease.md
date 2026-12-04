---
title: "CGColorSpaceRelease"
path: /documentation/coregraphics/cgcolorspacerelease
url: https://developer.apple.com/documentation/coregraphics/cgcolorspacerelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorSpaceRelease

*Function*

Decrements the retain count of a color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGColorSpaceRelease(CGColorSpaceRef space);
```

## Parameters

- `space`: The Quartz color space to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `cs` parameter is `NULL`.

## See Also

### Retaining and Releasing Color Spaces

- [`CGColorSpaceRetain`](cgcolorspaceretain.md) — Increments the retain count of a color space.
