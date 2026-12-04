---
title: "CGGradientRetain"
path: /documentation/coregraphics/cggradientretain
url: https://developer.apple.com/documentation/coregraphics/cggradientretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGGradientRetain

*Function*

Increments the retain count of a CGGradient object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGGradientRefCGGradientRetain(CGGradientRef gradient);
```

## Parameters

- `gradient`: The gradient object to retain.

## Return Value

The same gradient object that you passed in as the `gradient` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `gradient` parameter is `NULL`.

## See Also

### Retaining and Releasing a Gradient

- [`CGGradientRelease`](cggradientrelease.md) — Decrements the retain count of a CGGradient object.
