---
title: "compression"
path: /documentation/coreimage/cimodtransition/compression
url: https://developer.apple.com/documentation/coreimage/cimodtransition/compression
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# compression

*Instance Property*

The amount of stretching applied to the mod hole pattern.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var compression: Float { get set }
```

## Discussion

Holes in the center aren’t distorted as much as those at the edge of the image.

## See Also

### Instance Properties

- [`angle`](angle.md) — The angle of the mod hole pattern.
- [`center`](center.md) — The x and y position to use as the center of the effect.
- [`radius`](radius.md) — The radius of the undistorted mod holes in the pattern.
