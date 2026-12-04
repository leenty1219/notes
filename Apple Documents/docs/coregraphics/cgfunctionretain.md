---
title: "CGFunctionRetain"
path: /documentation/coregraphics/cgfunctionretain
url: https://developer.apple.com/documentation/coregraphics/cgfunctionretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGFunctionRetain

*Function*

Increments the retain count of a function object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGFunctionRefCGFunctionRetain(CGFunctionRef function);
```

## Parameters

- `function`: The function object to retain.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `function` parameter is `nil`.

## See Also

### Retaining and Releasing CGFunction Objects

- [`CGFunctionRelease`](cgfunctionrelease.md) — Decrements the retain count of a function object.
