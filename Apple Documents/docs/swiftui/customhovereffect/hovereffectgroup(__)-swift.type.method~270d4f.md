---
title: "hoverEffectGroup(_:)"
path: /documentation/swiftui/customhovereffect/hovereffectgroup(_:)-swift.type.method
url: https://developer.apple.com/documentation/swiftui/customhovereffect/hovereffectgroup(_:)-swift.type.method
kind: method
module: SwiftUI
platforms: "visionOS 26.0+"
---

# hoverEffectGroup(_:)

*Type Method*

Creates an effect that activates a named group of effects.

**Availability:** visionOS 26.0+

```swift
static func hoverEffectGroup(_ group: HoverEffectGroup?) -> GroupHoverEffect
```

## Parameters

- `group`: The `HoverEffectGroup` to activate when this view is hovered. If `nil`, this modifier has no effect.

## Return Value

An effect that activates the given hover group.
