---
title: "controlActiveState"
path: /documentation/swiftui/environmentvalues/controlactivestate
url: https://developer.apple.com/documentation/swiftui/environmentvalues/controlactivestate
kind: property
module: SwiftUI
platforms: "macOS 10.15+ (deprecated 27.2)"
---

# controlActiveState

*Instance Property*

The active appearance expected of controls in a window.

**Availability:** macOS 10.15+ (deprecated 27.2)

```swift
var controlActiveState: ControlActiveState { get set }
```

## Discussion

`ControlActiveState` and `EnvironmentValues.controlActiveState` are deprecated, use `EnvironmentValues.appearsActive` instead.

Starting with macOS 15.0, the value of this environment property is strictly mapped to and from `EnvironmentValues.appearsActive` as follows:

- `appearsActive == true`, `controlActiveState` returns `.key`
- `appearsActive == false`, `controlActiveState` returns `.inactive`
- `controlActiveState` is set to `.key` or `.active`, `appearsActive` will be set to `true`.
- `controlActiveState` is set to `.inactive`, `appearsActive` will be set to `false`.

## See Also

### Deprecated properties

- [`accessibilityShowButtonShapes`](accessibilityshowbuttonshapes.md) — Whether the system preference for Show Button Shapes is enabled. *(deprecated)*
- [`complicationRenderingMode`](complicationrenderingmode.md) — The complication rendering mode for the current environment. *(deprecated)*
- [`disableAutocorrection`](disableautocorrection.md) — A Boolean value that determines whether the view hierarchy has auto-correction enabled. *(deprecated)*
- [`presentationMode`](presentationmode.md) — A binding to the current presentation mode of the view associated with this environment. *(deprecated)*
- [`sizeCategory`](sizecategory.md) — The size of content. *(deprecated)*
- [`imagePlaygroundPersonalizationPolicy`](imageplaygroundpersonalizationpolicy.md) *(deprecated)*
