---
title: "CGColorSpaceRetain"
path: /documentation/coregraphics/cgcolorspaceretain
url: https://developer.apple.com/documentation/coregraphics/cgcolorspaceretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorSpaceRetain

*Function*

Increments the retain count of a color space.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGColorSpaceRefCGColorSpaceRetain(CGColorSpaceRef space);
```

## Parameters

- `space`: The Quartz color space to retain.

## Return Value

The same color space you passed in as the `space` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `cs` parameter is `NULL`.

## See Also

### Retaining and Releasing Color Spaces

- [`CGColorSpaceRelease`](cgcolorspacerelease.md) — Decrements the retain count of a color space.
