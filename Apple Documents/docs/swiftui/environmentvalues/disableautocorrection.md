---
title: "disableAutocorrection"
path: /documentation/swiftui/environmentvalues/disableautocorrection
url: https://developer.apple.com/documentation/swiftui/environmentvalues/disableautocorrection
kind: property
module: SwiftUI
platforms: "iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 8.0+ (deprecated 27.2)"
---

# disableAutocorrection

*Instance Property*

A Boolean value that determines whether the view hierarchy has auto-correction enabled.

**Availability:** iOS 13.0+ (deprecated 27.2), iPadOS 13.0+ (deprecated 27.2), Mac Catalyst 13.0+ (deprecated 27.2), macOS 10.15+ (deprecated 27.2), tvOS 13.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 8.0+ (deprecated 27.2)

```swift
var disableAutocorrection: Bool? { get set }
```

## Discussion

When the value is `nil`, SwiftUI uses the system default. The default value is `nil`.

## See Also

### Deprecated properties

- [`accessibilityShowButtonShapes`](accessibilityshowbuttonshapes.md) — Whether the system preference for Show Button Shapes is enabled. *(deprecated)*
- [`complicationRenderingMode`](complicationrenderingmode.md) — The complication rendering mode for the current environment. *(deprecated)*
- [`controlActiveState`](controlactivestate.md) — The active appearance expected of controls in a window. *(deprecated)*
- [`presentationMode`](presentationmode.md) — A binding to the current presentation mode of the view associated with this environment. *(deprecated)*
- [`sizeCategory`](sizecategory.md) — The size of content. *(deprecated)*
- [`imagePlaygroundPersonalizationPolicy`](imageplaygroundpersonalizationpolicy.md) *(deprecated)*
