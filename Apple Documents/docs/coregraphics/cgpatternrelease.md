---
title: "CGPatternRelease"
path: /documentation/coregraphics/cgpatternrelease
url: https://developer.apple.com/documentation/coregraphics/cgpatternrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPatternRelease

*Function*

Decrements the retain count of a Core Graphics pattern.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGPatternRelease(CGPatternRef pattern);
```

## Parameters

- `pattern`: The pattern to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `pattern` parameteris `NULL`.

## See Also

### Retaining and Releasing a Pattern

- [`CGPatternRetain`](cgpatternretain.md) — Increments the retain count of a Core Graphics pattern.
