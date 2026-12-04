---
title: "onlyShadows"
path: /documentation/coregraphics/cgwindowimageoption/onlyshadows
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/onlyshadows
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# onlyShadows

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var onlyShadows: CGWindowImageOption { get }
```

## Discussion

When capturing the window, only the shadow effects are captured.

## See Also

### Type Properties

- [`bestResolution`](bestresolution.md) — When capturing the window, return the best image resolution. The returned image size may be different than the screen size.
- [`boundsIgnoreFraming`](boundsignoreframing.md)
- [`nominalResolution`](nominalresolution.md) — When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.
- [`shouldBeOpaque`](shouldbeopaque.md)
