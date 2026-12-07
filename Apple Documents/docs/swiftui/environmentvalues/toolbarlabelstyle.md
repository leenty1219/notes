---
title: "toolbarLabelStyle"
path: /documentation/swiftui/environmentvalues/toolbarlabelstyle
url: https://developer.apple.com/documentation/swiftui/environmentvalues/toolbarlabelstyle
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# toolbarLabelStyle

*Instance Property*

The label style to apply to controls within a toolbar.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var toolbarLabelStyle: ToolbarLabelStyle? { get }
```

## Discussion

The default is `nil` for items outside the window toolbar.

## See Also

### Styling a toolbar

- [`toolbarColorScheme(_:for:)`](../view/toolbarcolorscheme(__for_)~3d513f.md) — Specifies the preferred color scheme of a bar managed by SwiftUI.
- [`toolbarForegroundStyle(_:for:)`](../view/toolbarforegroundstyle(__for_)~2376c9.md) — Specifies the preferred foreground style of bars managed by SwiftUI.
- [`windowToolbarStyle(_:)`](../scene/windowtoolbarstyle(__)~f828f3.md) — Sets the style for the toolbar defined within this scene.
- [`WindowToolbarStyle`](../windowtoolbarstyle.md) — A specification for the appearance and behavior of a window’s toolbar.
- [`ToolbarLabelStyle`](../toolbarlabelstyle.md) — The label style of a toolbar.
- [`SpacerSizing`](../spacersizing.md) — A type which defines how spacers should size themselves.
- [`toolbarBackground(_:for:)`](../view/toolbarbackground(__for_)~9c0c2a.md) — Specifies the preferred shape style of the background of a bar managed by SwiftUI.
