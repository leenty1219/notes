---
title: "compactMenu"
path: /documentation/swiftui/controlgroupstyle/compactmenu
url: https://developer.apple.com/documentation/swiftui/controlgroupstyle/compactmenu
kind: property
module: SwiftUI
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, visionOS 1.0+"
---

# compactMenu

*Type Property*

A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, visionOS 1.0+

```swift
@export(implementation) nonisolated static var compactMenu: CompactMenuControlGroupStyle { get }
```

## Discussion

To apply this style to a control group, or to a view that contains control groups, use the [`controlGroupStyle(_:)`](../view/controlgroupstyle(__)~2e8f5e.md) modifier.

## See Also

### Getting built-in control group styles

- [`automatic`](automatic.md) — The default control group style.
- [`menu`](menu.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`navigation`](navigation.md) — The navigation control group style.
- [`palette`](palette.md) — A control group style that presents its content as a palette.
