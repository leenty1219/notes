---
title: "bestResolution"
path: /documentation/coregraphics/cgwindowimageoption/bestresolution
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/bestresolution
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# bestResolution

*Type Property*

When capturing the window, return the best image resolution. The returned image size may be different than the screen size.

**Availability:** Mac Catalyst, macOS

```swift
static var bestResolution: CGWindowImageOption { get }
```

## See Also

### Type Properties

- [`boundsIgnoreFraming`](boundsignoreframing.md)
- [`nominalResolution`](nominalresolution.md) — When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.
- [`onlyShadows`](onlyshadows.md)
- [`shouldBeOpaque`](shouldbeopaque.md)
