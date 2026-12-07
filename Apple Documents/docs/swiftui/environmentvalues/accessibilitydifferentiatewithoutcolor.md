---
title: "accessibilityDifferentiateWithoutColor"
path: /documentation/swiftui/environmentvalues/accessibilitydifferentiatewithoutcolor
url: https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilitydifferentiatewithoutcolor
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# accessibilityDifferentiateWithoutColor

*Instance Property*

Whether the system preference for Differentiate without Color is enabled.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var accessibilityDifferentiateWithoutColor: Bool { get }
```

## Discussion

If this is true, UI should not convey information using color alone and instead should use shapes or glyphs to convey information.

## See Also

### Managing color

- [`accessibilityIgnoresInvertColors(_:)`](../view/accessibilityignoresinvertcolors(__)~d851d2.md) — Sets whether this view should ignore the system Smart Invert setting.
- [`accessibilityInvertColors`](accessibilityinvertcolors.md) — Whether the system preference for Invert Colors is enabled.
