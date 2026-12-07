---
title: "allowedDynamicRange"
path: /documentation/swiftui/environmentvalues/alloweddynamicrange
url: https://developer.apple.com/documentation/swiftui/environmentvalues/alloweddynamicrange
kind: property
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# allowedDynamicRange

*Instance Property*

The allowed dynamic range for the view, or nil.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var allowedDynamicRange: Image.DynamicRange? { get set }
```

## See Also

### View attributes

- [`backgroundMaterial`](backgroundmaterial.md) — The material underneath the current view.
- [`backgroundProminence`](backgroundprominence.md) — The prominence of the background underneath views associated with this environment.
- [`backgroundStyle`](backgroundstyle.md) — An optional style that overrides the default system background style when set.
- [`badgeProminence`](badgeprominence.md) — The prominence to apply to badges associated with this environment.
- [`contentTransition`](contenttransition.md) — The current method of animating the contents of views.
- [`contentTransitionAddsDrawingGroup`](contenttransitionaddsdrawinggroup.md) — A Boolean value that controls whether views that render content transitions use GPU-accelerated rendering.
- [`defaultMinListHeaderHeight`](defaultminlistheaderheight.md) — The default minimum height of a header in a list.
- [`defaultMinListRowHeight`](defaultminlistrowheight.md) — The default minimum height of rows in a list.
- [`headerProminence`](headerprominence.md) — The prominence to apply to section headers within a view.
- [`physicalMetrics`](physicalmetrics.md) — The physical metrics associated with a scene.
- [`realityKitScene`](realitykitscene.md)
- [`realityViewCameraControls`](realityviewcameracontrols.md) — The camera controls for the reality view.
- [`redactionReasons`](redactionreasons.md) — The current redaction reasons applied to the view hierarchy.
- [`springLoadingBehavior`](springloadingbehavior.md) — The behavior of spring loaded interactions for the views associated with this environment.
- [`symbolRenderingMode`](symbolrenderingmode.md) — The current symbol rendering mode, or `nil` denoting that the mode is picked automatically using the current image and foreground style as parameters.
