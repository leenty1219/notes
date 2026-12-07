---
title: "cgColor"
path: /documentation/swiftui/color/cgcolor
url: https://developer.apple.com/documentation/swiftui/color/cgcolor
kind: property
module: SwiftUI
platforms: "iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), tvOS 14.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 7.0+ (deprecated 27.2)"
---

# cgColor

*Instance Property*

A Core Graphics representation of the color, if available.

**Availability:** iOS 14.0+ (deprecated 27.2), iPadOS 14.0+ (deprecated 27.2), Mac Catalyst 14.0+ (deprecated 27.2), macOS 11.0+ (deprecated 27.2), tvOS 14.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 7.0+ (deprecated 27.2)

```swift
var cgColor: CGColor? { get }
```

## Discussion

You can get a [`CGColor`](../../coregraphics/cgcolor.md) instance from a constant SwiftUI color. This includes colors you create from a Core Graphics color, from RGB or HSB components, or from constant UIKit and AppKit colors.

For a dynamic color, like one you load from an Asset Catalog using [`init(_:bundle:)`](init(__bundle_)~aaf62a.md), or one you create from a dynamic UIKit or AppKit color, this property is `nil`. To evaluate all types of colors, use the `resolve(in:)` method.

## See Also

### Creating a color from another color

- [`init(uiColor:)`](init(uicolor_)~aa7453.md) — Creates a color from a UIKit color.
- [`init(nsColor:)`](init(nscolor_)~ee6b25.md) — Creates a color from an AppKit color.
- [`init(cgColor:)`](init(cgcolor_)~b0d567.md) — Creates a color from a Core Graphics color.
