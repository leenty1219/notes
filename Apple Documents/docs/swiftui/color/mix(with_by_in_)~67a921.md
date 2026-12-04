---
title: "mix(with:by:in:)"
path: /documentation/swiftui/color/mix(with:by:in:)
url: https://developer.apple.com/documentation/swiftui/color/mix(with:by:in:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# mix(with:by:in:)

*Instance Method*

Returns a version of self mixed with `rhs` by the amount specified by `fraction`.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func mix(with rhs: Color, by fraction: Double, in colorSpace: Gradient.ColorSpace = .perceptual) -> Color
```

## Parameters

- `rhs`: The color to mix `self` with.
- `fraction`: The amount of blending, `0.5` means `self` is mixed in equal parts with `rhs`.
- `colorSpace`: The color space used to mix the colors.

## Return Value

A new `Color` based on `self` and `rhs`.

## See Also

### Modifying a color

- [`opacity(_:)`](opacity(__)~09a993.md) — Multiplies the opacity of the color by the given amount.
- [`gradient`](gradient.md) — Returns the standard gradient for the color `self`.
- [`exposureAdjust(_:)`](exposureadjust(__)~c5e53f.md) — Returns a new color with an exposure adjustment applied.
- [`headroom(_:)`](headroom(__)~148d2c.md) — Creates a new color with specified HDR content headroom.
