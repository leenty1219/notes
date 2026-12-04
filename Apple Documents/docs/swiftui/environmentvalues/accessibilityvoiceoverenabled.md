---
title: "accessibilityVoiceOverEnabled"
path: /documentation/swiftui/environmentvalues/accessibilityvoiceoverenabled
url: https://developer.apple.com/documentation/swiftui/environmentvalues/accessibilityvoiceoverenabled
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# accessibilityVoiceOverEnabled

*Instance Property*

A Boolean value that indicates whether the VoiceOver screen reader is in use.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var accessibilityVoiceOverEnabled: Bool { get }
```

## Discussion

The state changes as the user turns on or off the VoiceOver screen reader.

## See Also

### Accessibility

- [`accessibilityAssistiveAccessEnabled`](accessibilityassistiveaccessenabled.md) — A Boolean value that indicates whether Assistive Access is in use.
- [`accessibilityDimFlashingLights`](accessibilitydimflashinglights.md) — Whether the setting to reduce flashing or strobing lights in video content is on. This setting can also be used to determine if UI in playback controls should be shown to indicate upcoming content that includes flashing or strobing lights.
- [`accessibilityDifferentiateWithoutColor`](accessibilitydifferentiatewithoutcolor.md) — Whether the system preference for Differentiate without Color is enabled.
- [`accessibilityEnabled`](accessibilityenabled.md) — A Boolean value that indicates whether the user has enabled an assistive technology.
- [`accessibilityInvertColors`](accessibilityinvertcolors.md) — Whether the system preference for Invert Colors is enabled.
- [`accessibilityLargeContentViewerEnabled`](accessibilitylargecontentviewerenabled.md) — Whether the Large Content Viewer is enabled.
- [`accessibilityPlayAnimatedImages`](accessibilityplayanimatedimages.md) — Whether the setting for playing animations in an animated image is on. When this value is false, any presented image that contains animation should not play automatically.
- [`accessibilityPrefersHeadAnchorAlternative`](accessibilityprefersheadanchoralternative.md) — Whether the system setting to prefer alternatives to head-anchored content is on.
- [`accessibilityPrefersCrossFadeTransitions`](accessibilitypreferscrossfadetransitions.md) — A Boolean value that indicates whether the Reduce Motion and the Prefer Cross-Fade Transitions settings are in an enabled state.
- [`accessibilityQuickActionsEnabled`](accessibilityquickactionsenabled.md) — A Boolean that indicates whether the quick actions feature is enabled.
- [`accessibilityReduceMotion`](accessibilityreducemotion.md) — Whether the system preference for Reduce Motion is enabled.
- [`accessibilityReduceTransparency`](accessibilityreducetransparency.md) — Whether the system preference for Reduce Transparency is enabled.
- [`accessibilitySwitchControlEnabled`](accessibilityswitchcontrolenabled.md) — A Boolean value that indicates whether the Switch Control motor accessibility feature is in use.
- [`legibilityWeight`](legibilityweight.md) — The font weight to apply to text.
