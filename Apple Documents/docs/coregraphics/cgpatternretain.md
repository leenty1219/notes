---
title: "CGPatternRetain"
path: /documentation/coregraphics/cgpatternretain
url: https://developer.apple.com/documentation/coregraphics/cgpatternretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPatternRetain

*Function*

Increments the retain count of a Core Graphics pattern.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGPatternRefCGPatternRetain(CGPatternRef pattern);
```

## Parameters

- `pattern`: The pattern to retain.

## Return Value

The same pattern youpassed in as the `pattern` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md),except that it does not cause an error if the `pattern` parameteris `NULL`.

## See Also

### Retaining and Releasing a Pattern

- [`CGPatternRelease`](cgpatternrelease.md) — Decrements the retain count of a Core Graphics pattern.
