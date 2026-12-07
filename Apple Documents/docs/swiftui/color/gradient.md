---
title: "gradient"
path: /documentation/swiftui/color/gradient
url: https://developer.apple.com/documentation/swiftui/color/gradient
kind: property
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# gradient

*Instance Property*

Returns the standard gradient for the color `self`.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var gradient: AnyGradient { get }
```

## Discussion

For example, filling a rectangle with a gradient derived from the standard blue color:

```swift
Rectangle().fill(.blue.gradient)
```

## See Also

### Modifying a color

- [`opacity(_:)`](opacity(__)~09a993.md) — Multiplies the opacity of the color by the given amount.
- [`mix(with:by:in:)`](mix(with_by_in_)~67a921.md) — Returns a version of self mixed with `rhs` by the amount specified by `fraction`.
- [`exposureAdjust(_:)`](exposureadjust(__)~c5e53f.md) — Returns a new color with an exposure adjustment applied.
- [`headroom(_:)`](headroom(__)~148d2c.md) — Creates a new color with specified HDR content headroom.
