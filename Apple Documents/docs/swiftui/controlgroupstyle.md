---
title: "ControlGroupStyle"
path: /documentation/swiftui/controlgroupstyle
url: https://developer.apple.com/documentation/swiftui/controlgroupstyle
kind: protocol
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# ControlGroupStyle

*Protocol*

Defines the implementation of all control groups within a view hierarchy.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency protocol ControlGroupStyle
```

## Overview

To configure the current `ControlGroupStyle` for a view hierarchy, use the [`controlGroupStyle(_:)`](view/controlgroupstyle(__)~2e8f5e.md) modifier.

A type conforming to this protocol inherits `@preconcurrency @MainActor` isolation from the protocol if the conformance is included in the type’s base declaration:

```swift
struct MyCustomType: Transition {
    // `@preconcurrency @MainActor` isolation by default
}
```

Isolation to the main actor is the default, but it’s not required. Declare the conformance in an extension to opt out of main actor isolation:

```swift
extension MyCustomType: Transition {
    // `nonisolated` by default
}
```

## Topics

### Getting built-in control group styles

- [`automatic`](controlgroupstyle/automatic.md) — The default control group style.
- [`compactMenu`](controlgroupstyle/compactmenu.md) — A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`menu`](controlgroupstyle/menu.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`navigation`](controlgroupstyle/navigation.md) — The navigation control group style.
- [`palette`](controlgroupstyle/palette.md) — A control group style that presents its content as a palette.

### Creating custom control group styles

- [`makeBody(configuration:)`](controlgroupstyle/makebody(configuration_)~f7928d.md) — Creates a view representing the body of a control group.
- [`ControlGroupStyle.Configuration`](controlgroupstyle/configuration.md) — The properties of a `ControlGroup` instance being created.
- [`Body`](controlgroupstyle/body.md) — A view representing the body of a control group.

### Supporting types

- [`AutomaticControlGroupStyle`](automaticcontrolgroupstyle.md) — The default control group style.
- [`CompactMenuControlGroupStyle`](compactmenucontrolgroupstyle.md) — A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`MenuControlGroupStyle`](menucontrolgroupstyle.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`NavigationControlGroupStyle`](navigationcontrolgroupstyle.md) — The navigation control group style.
- [`PaletteControlGroupStyle`](palettecontrolgroupstyle.md) — A control group style that presents its content as a palette.

## Relationships

### Conforming Types

- [`AutomaticControlGroupStyle`](automaticcontrolgroupstyle.md) — The default control group style.
- [`CompactMenuControlGroupStyle`](compactmenucontrolgroupstyle.md) — A control group style that presents its content as a compact menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`MenuControlGroupStyle`](menucontrolgroupstyle.md) — A control group style that presents its content as a menu when the user presses the control, or as a submenu when nested within a larger menu.
- [`NavigationControlGroupStyle`](navigationcontrolgroupstyle.md) — The navigation control group style.
- [`PaletteControlGroupStyle`](palettecontrolgroupstyle.md) — A control group style that presents its content as a palette.

## See Also

### Styling groups

- [`controlGroupStyle(_:)`](view/controlgroupstyle(__)~2e8f5e.md) — Sets the style for control groups within this view.
- [`ControlGroupStyleConfiguration`](controlgroupstyleconfiguration.md) — The properties of a control group.
- [`formStyle(_:)`](view/formstyle(__)~150eaa.md) — Sets the style for forms in a view hierarchy.
- [`FormStyle`](formstyle.md) — The appearance and behavior of a form.
- [`FormStyleConfiguration`](formstyleconfiguration.md) — The properties of a form instance.
- [`groupBoxStyle(_:)`](view/groupboxstyle(__)~152044.md) — Sets the style for group boxes within this view.
- [`GroupBoxStyle`](groupboxstyle.md) — A type that specifies the appearance and interaction of all group boxes within a view hierarchy.
- [`GroupBoxStyleConfiguration`](groupboxstyleconfiguration.md) — The properties of a group box instance.
- [`indexViewStyle(_:)`](view/indexviewstyle(__)~716a87.md) — Sets the style for the index view within the current environment.
- [`IndexViewStyle`](indexviewstyle.md) — Defines the implementation of all `IndexView` instances within a view hierarchy.
- [`labeledContentStyle(_:)`](view/labeledcontentstyle(__)~f85547.md) — Sets a style for labeled content.
- [`LabeledContentStyle`](labeledcontentstyle.md) — The appearance and behavior of a labeled content instance..
- [`LabeledContentStyleConfiguration`](labeledcontentstyleconfiguration.md) — The properties of a labeled content instance.
