---
title: "shouldBeOpaque"
path: /documentation/coregraphics/cgwindowimageoption/shouldbeopaque
url: https://developer.apple.com/documentation/coregraphics/cgwindowimageoption/shouldbeopaque
kind: property
module: Core Graphics
platforms: "Mac Catalyst, macOS"
---

# shouldBeOpaque

*Type Property*

**Availability:** Mac Catalyst, macOS

```swift
static var shouldBeOpaque: CGWindowImageOption { get }
```

## Discussion

When capturing the window, partially transparent areas are backed by a solid white color so that the resulting image is fully opaque. You can combine this option with other options.

## See Also

### Type Properties

- [`bestResolution`](bestresolution.md) — When capturing the window, return the best image resolution. The returned image size may be different than the screen size.
- [`boundsIgnoreFraming`](boundsignoreframing.md)
- [`nominalResolution`](nominalresolution.md) — When capturing the window, return the nominal image resolution. The returned image size is the same as the screen size.
- [`onlyShadows`](onlyshadows.md)
