---
title: "nominalResolution"
path: /documentation/coregraphics/cgwindowimageoption/nominalresolution
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/nominalresolution
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# nominalResolution

*Type Property*

When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.

**Availability:** Mac Catalyst, macOS

```swift
static var nominalResolution: CGWindowImageOption { get }
```

## See Also

### Type Properties

- [`bestResolution`](bestresolution.md) — When capturing the window, return the best image resolution. The returned image size may be different than the screen size.
- [`boundsIgnoreFraming`](boundsignoreframing.md)
- [`onlyShadows`](onlyshadows.md)
- [`shouldBeOpaque`](shouldbeopaque.md)
