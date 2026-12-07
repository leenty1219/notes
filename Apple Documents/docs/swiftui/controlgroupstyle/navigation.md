---
title: "navigation"
path: /documentation/swiftui/controlgroupstyle/navigation
url: https://developer.apple.com/documentation/swiftui/controlgroupstyle/navigation
kind: property
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# navigation

*Type Property*

The navigation control group style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
@MainActor @export(implementation) @preconcurrency static var navigation: NavigationControlGroupStyle { get }
```

## Discussion

Use this style to group controls related to navigation, such as back/forward buttons or timeline navigation controls.

The navigation control group style can vary by platform. On iOS, it renders as individual borderless buttons, while on macOS, it displays as a separated momentary segmented control.

To apply this style to a control group or to a view that contains a control group, use the [`controlGroupStyle(_:)`](../view/controlgroupstyle(__)~2e8f5e.md) modifier.

## See Also

### Getting built-in control group styles

- [`automatic`](automatic.md) — The default control group style.
- [`compactMenu`](compactmenu.md) — A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`menu`](menu.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`palette`](palette.md) — A control group style that presents its content as a palette.
