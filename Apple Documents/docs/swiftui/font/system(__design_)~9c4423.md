---
title: "system(_:design:)"
path: /documentation/swiftui/font/system(_:design:)
url: https://developer.apple.com/documentation/swiftui/font/system(_:design:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)"
---

# system(_:design:)

*Type Method*

Gets a system font with the given text style and design.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 6.0+ (deprecated 27.2)

```swift
static func system(_ style: Font.TextStyle, design: Font.Design = .default) -> Font
```

## See Also

### Getting system fonts

- [`system(_:design:weight:)`](system(__design_weight_)~ec2894.md) — Gets a system font that uses the specified style, design, and weight.
- [`Font.Design`](design.md) — A design to use for fonts.
- [`Font.TextStyle`](textstyle.md) — A dynamic text style to use for fonts.
- [`Font.Weight`](weight.md) — A weight to use for fonts.
- [`system(size:weight:design:)`](system(size_weight_design_)-697b2~3d58e8.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text.
- [`system(size:weight:design:)`](system(size_weight_design_)-73a88~c9d169.md) — Specifies a system font to use, along with the style, weight, and any design parameters you want applied to the text. *(deprecated)*
