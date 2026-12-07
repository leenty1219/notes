---
title: "CGFontRelease"
path: /documentation/coregraphics/cgfontrelease
url: https://developer.apple.com/documentation/coregraphics/cgfontrelease
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGFontRelease

*Function*

Decrements the retain count of a font.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern void CGFontRelease(CGFontRef font);
```

## Parameters

- `font`: The font to release.

## Discussion

This function is equivalent to [`CFRelease`](../corefoundation/cfrelease.md), except that it does not cause an error if the `font` parameter is `NULL`.

## See Also

### Retaining and Releasing a CGFont Object

- [`CGFontRetain`](cgfontretain.md) — Increments the retain count of a font.
