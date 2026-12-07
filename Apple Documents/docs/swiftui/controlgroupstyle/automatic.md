---
title: "automatic"
path: /documentation/swiftui/controlgroupstyle/automatic
url: https://developer.apple.com/documentation/swiftui/controlgroupstyle/automatic
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# automatic

*Type Property*

The default control group style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
@MainActor @export(implementation) @preconcurrency static var automatic: AutomaticControlGroupStyle { get }
```

## Discussion

The default control group style can vary by platform. By default, both platforms use a momentary segmented control style that’s appropriate for the environment in which it is rendered.

You can override a control group’s style. To apply the default style to a control group or to a view that contains a control group, use the [`controlGroupStyle(_:)`](../view/controlgroupstyle(__)~2e8f5e.md) modifier.

## See Also

### Getting built-in control group styles

- [`compactMenu`](compactmenu.md) — A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`menu`](menu.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`navigation`](navigation.md) — The navigation control group style.
- [`palette`](palette.md) — A control group style that presents its content as a palette.
