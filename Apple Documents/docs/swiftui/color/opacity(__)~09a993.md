---
title: "opacity(_:)"
path: /documentation/swiftui/color/opacity(_:)
url: https://developer.apple.com/documentation/swiftui/color/opacity(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# opacity(_:)

*Instance Method*

Multiplies the opacity of the color by the given amount.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func opacity(_ opacity: Double) -> Color
```

## Parameters

- `opacity`: The amount by which to multiply the opacity of the color.

## Return Value

A view with modified opacity.

## See Also

### Modifying a color

- [`gradient`](gradient.md) — Returns the standard gradient for the color `self`.
- [`mix(with:by:in:)`](mix(with_by_in_)~67a921.md) — Returns a version of self mixed with `rhs` by the amount specified by `fraction`.
- [`exposureAdjust(_:)`](exposureadjust(__)~c5e53f.md) — Returns a new color with an exposure adjustment applied.
- [`headroom(_:)`](headroom(__)~148d2c.md) — Creates a new color with specified HDR content headroom.
