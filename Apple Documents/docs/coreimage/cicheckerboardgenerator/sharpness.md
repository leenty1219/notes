---
title: "sharpness"
path: /documentation/coreimage/cicheckerboardgenerator/sharpness
url: https://developer.apple.com/documentation/coreimage/cicheckerboardgenerator/sharpness
kind: property
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# sharpness

*Instance Property*

The sharpness of the edges in the pattern.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var sharpness: Float { get set }
```

## Discussion

The smaller the value, the more blurry the pattern. Values range from 0.0 to 1.0.

## See Also

### Instance Properties

- [`center`](center.md) — The center of the effect as x and y coordinates.
- [`color0`](color0.md) — A color to use for the first set of squares.
- [`color1`](color1.md) — A color to use for the second set of squares.
- [`width`](width.md) — The width of the squares in the pattern.
