---
title: "boundsIgnoreFraming"
path: /documentation/coregraphics/cgwindowimageoption/boundsignoreframing
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/boundsignoreframing
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# boundsIgnoreFraming

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var boundsIgnoreFraming: CGWindowImageOption { get }
```

## Discussion

When the requested capture rectangle is [`CGRectNull`](../cgrectnull.md), using this option captures the window area only and does not capture the area occupied by any window framing effects.

## See Also

### Type Properties

- [`bestResolution`](bestresolution.md) — When capturing the window, return the best image resolution. The returned image size may be different than the screen size.
- [`nominalResolution`](nominalresolution.md) — When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.
- [`onlyShadows`](onlyshadows.md)
- [`shouldBeOpaque`](shouldbeopaque.md)
