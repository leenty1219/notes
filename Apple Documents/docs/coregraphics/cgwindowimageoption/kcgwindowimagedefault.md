---
title: "kCGWindowImageDefault"
path: /documentation/coregraphics/cgwindowimageoption/kcgwindowimagedefault
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/kcgwindowimagedefault
kind: case
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# kCGWindowImageDefault

*Enumeration Case*

**Availability:** Mac Catalyst, macOS

```occ
kCGWindowImageDefault
```

## Discussion

When the requested capture rectangle is [`CGRectNull`](../cgrectnull.md), using this option captures the entire window plus the area required to display any framing effects, such as the window’s shadow. This is the default behavior.

## See Also

### Type Properties

- [`bestResolution`](bestresolution.md) — When capturing the window, return the best image resolution. The returned image size may be different than the screen size.
- [`boundsIgnoreFraming`](boundsignoreframing.md)
- [`nominalResolution`](nominalresolution.md) — When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.
- [`onlyShadows`](onlyshadows.md)
- [`shouldBeOpaque`](shouldbeopaque.md)
