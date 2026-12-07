---
title: "CGColorRetain"
path: /documentation/coregraphics/cgcolorretain
url: https://developer.apple.com/documentation/coregraphics/cgcolorretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGColorRetain

*Function*

Increments the retain count of a color.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.3+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGColorRefCGColorRetain(CGColorRef color);
```

## Parameters

- `color`: The color to retain.

## Return Value

The same color you passed in as the `color` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `color` parameter is `NULL`.

## See Also

### Retaining and Releasing Color Objects

- [`CGColorRelease`](cgcolorrelease.md) — Decrements the retain count of a color.
