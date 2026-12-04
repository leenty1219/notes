---
title: "CGFontRetain"
path: /documentation/coregraphics/cgfontretain
url: https://developer.apple.com/documentation/coregraphics/cgfontretain
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGFontRetain

*Function*

Increments the retain count of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern CGFontRefCGFontRetain(CGFontRef font);
```

## Parameters

- `font`: The font to retain.

## Return Value

The same font you specified in the `font` parameter.

## Discussion

This function is equivalent to [`CFRetain`](../corefoundation/cfretain.md), except that it does not cause an error if the `font` parameter is `NULL`.

## See Also

### Retaining and Releasing a CGFont Object

- [`CGFontRelease`](cgfontrelease.md) — Decrements the retain count of a font.
