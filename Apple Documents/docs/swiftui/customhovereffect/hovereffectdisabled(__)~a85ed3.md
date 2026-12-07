---
title: "hoverEffectDisabled(_:)"
path: /documentation/swiftui/customhovereffect/hovereffectdisabled(_:)
url: https://developer.apple.com/documentation/swiftui/customhovereffect/hovereffectdisabled(_:)
kind: method
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+"
---

# hoverEffectDisabled(_:)

*Instance Method*

Disables this hover effect.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+

```swift
func hoverEffectDisabled(_ isDisabled: Bool = true) -> some CustomHoverEffect

```

## Parameters

- `isDisabled`: A Boolean value that determines whether the hover effect is disabled or not. Specifying `true` takes precedence over `false`. Default: `true`.

## Return Value

A conditionally disabled hover effect.

## Discussion

Use `hoverEffectDisabled(_:)` to prevent a hover effect from becoming active. When an effect is disabled, all contained effects are also disabled and cannot be re-enabled.

In the following example, the scale effect is disabled if the `accessibilityReduceMotion` setting is enabled:

```swift
struct ScaleAndFadeEffect: CustomHoverEffect {
    @Environment(\.accessibilityReduceMotion) var accessibilityReduceMotion
    func body(content: Content) -> some CustomHoverEffect {
        content.hoverEffect { effect, isActive, _ in
            effect.scaleEffect(!isActive ? 0.95 : 1.05)
        }
        .hoverEffectDisabled(accessibilityReduceMotion)
        .hoverEffect { effect, isActive, _ in
            effect.opacity(!isActive ? 0.9 : 1)
        }
    }
}
```

## See Also

### Creating custom hover effects

- [`hoverEffect(_:in:isEnabled:)`](hovereffect(__in_isenabled_)~6aebb0.md) — Applies this effect in parallel with the given `effect`.
- [`hoverEffect(in:isEnabled:body:)`](hovereffect(in_isenabled_body_)-swift.method~2a6383.md) — Applies a hover effect based on the current phase.
- [`hoverEffectGroup(_:)`](hovereffectgroup(__)-swift.method~dcfc98.md) — Activates this effect as part of an effect group.
- [`hoverEffectGroup(id:in:behavior:)`](hovereffectgroup(id_in_behavior_)-swift.method~581adc.md) — Activates this effect as part of an effect group.
