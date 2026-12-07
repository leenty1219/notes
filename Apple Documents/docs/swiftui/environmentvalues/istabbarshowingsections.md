---
title: "isTabBarShowingSections"
path: /documentation/swiftui/environmentvalues/istabbarshowingsections
url: https://developer.apple.com/documentation/swiftui/environmentvalues/istabbarshowingsections
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# isTabBarShowingSections

*Instance Property*

A Boolean value that determines whether a tab view shows the expanded contents of a tab section.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var isTabBarShowingSections: Bool { get }
```

## See Also

### Configuring a tab bar

- [`defaultAdaptableTabBarPlacement(_:)`](../view/defaultadaptabletabbarplacement(__)~888333.md) — Specifies the default placement for the tabs in a tab view using the adaptable sidebar style.
- [`defaultTabBarPlacement(_:)`](../view/defaulttabbarplacement(__)~957280.md) — Specifies the preferred placement for the tabs of a [`TabView`](../tabview.md) in the [`sidebarAdaptable`](../tabviewstyle/sidebaradaptable.md) style on platforms where the tab bar cannot adapt between different representations, and only...
- [`tabViewSidebarHeader(content:)`](../view/tabviewsidebarheader(content_)~64ca6a.md) — Adds a custom header to the sidebar of a tab view.
- [`tabViewSidebarFooter(content:)`](../view/tabviewsidebarfooter(content_)~0020fd.md) — Adds a custom footer to the sidebar of a tab view.
- [`tabViewSidebarBottomBar(content:)`](../view/tabviewsidebarbottombar(content_)~ae44ed.md) — Adds a custom bottom bar to the sidebar of a tab view.
- [`AdaptableTabBarPlacement`](../adaptabletabbarplacement.md) — A placement for tabs in a tab view using the adaptable sidebar style.
- [`tabBarPlacement`](tabbarplacement.md) — The current placement of the tab bar.
- [`TabBarPlacement`](../tabbarplacement.md) — A placement for tabs in a tab view.
- [`tabBarMinimizeBehavior(_:)`](../view/tabbarminimizebehavior(__)~5918c0.md) — Sets the behavior for tab bar minimization.
- [`TabBarMinimizeBehavior`](../tabbarminimizebehavior.md) — A behavior that determines when a tab bar minimizes.
- [`TabViewBottomAccessoryPlacement`](../tabviewbottomaccessoryplacement.md) — A placement of the bottom accessory in a tab view. You can use this to adjust the content of the accessory view based on the placement.
