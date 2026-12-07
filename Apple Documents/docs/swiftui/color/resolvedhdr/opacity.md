---
title: "opacity"
path: /documentation/swiftui/color/resolvedhdr/opacity
url: https://developer.apple.com/documentation/swiftui/color/resolvedhdr/opacity
kind: property
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# opacity

*Instance Property*

The opacity of the color, in the range `0` to `1`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@export(implementation) var opacity: Float { get set }
```

## Discussion

A value of `0` means 100% transparency, while a value of `1` means 100% opacity.

## See Also

### Getting color properties

- [`red`](red.md) — The amount of red in the color in the extended sRGB color space.
- [`green`](green.md) — The amount of green in the color in the extended sRGB color space.
- [`blue`](blue.md) — The amount of blue in the color in the extended sRGB color space.
- [`linearRed`](linearred.md) — The amount of red in the color in the extended sRGB color space variant with linear gamma.
- [`linearGreen`](lineargreen.md) — The amount of green in the color in the extended sRGB color space variant with linear gamma.
- [`linearBlue`](linearblue.md) — The amount of blue in the color in the extended sRGB color space variant with linear gamma.
- [`headroom`](headroom.md) — The content headroom of the color.
