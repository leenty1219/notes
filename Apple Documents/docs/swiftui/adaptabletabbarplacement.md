---
title: "AdaptableTabBarPlacement"
path: /documentation/swiftui/adaptabletabbarplacement
url: https://developer.apple.com/documentation/swiftui/adaptabletabbarplacement
kind: struct
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AdaptableTabBarPlacement

*Structure*

A placement for tabs in a tab view using the adaptable sidebar style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct AdaptableTabBarPlacement
```

## Topics

### Type Properties

- [`automatic`](adaptabletabbarplacement/automatic.md) — The automatic placement.
- [`sidebar`](adaptabletabbarplacement/sidebar.md) — The sidebar of a tab view.
- [`tabBar`](adaptabletabbarplacement/tabbar.md) — The tab bar of a tab view.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Configuring a tab bar

- [`defaultAdaptableTabBarPlacement(_:)`](view/defaultadaptabletabbarplacement(__)~888333.md) — Specifies the default placement for the tabs in a tab view using the adaptable sidebar style.
- [`defaultTabBarPlacement(_:)`](view/defaulttabbarplacement(__)~957280.md) — Specifies the preferred placement for the tabs of a [`TabView`](tabview.md) in the [`sidebarAdaptable`](tabviewstyle/sidebaradaptable.md) style on platforms where the tab bar cannot adapt between different representations, and only one r...
- [`tabViewSidebarHeader(content:)`](view/tabviewsidebarheader(content_)~64ca6a.md) — Adds a custom header to the sidebar of a tab view.
- [`tabViewSidebarFooter(content:)`](view/tabviewsidebarfooter(content_)~0020fd.md) — Adds a custom footer to the sidebar of a tab view.
- [`tabViewSidebarBottomBar(content:)`](view/tabviewsidebarbottombar(content_)~ae44ed.md) — Adds a custom bottom bar to the sidebar of a tab view.
- [`tabBarPlacement`](environmentvalues/tabbarplacement.md) — The current placement of the tab bar.
- [`TabBarPlacement`](tabbarplacement.md) — A placement for tabs in a tab view.
- [`isTabBarShowingSections`](environmentvalues/istabbarshowingsections.md) — A Boolean value that determines whether a tab view shows the expanded contents of a tab section.
- [`tabBarMinimizeBehavior(_:)`](view/tabbarminimizebehavior(__)~5918c0.md) — Sets the behavior for tab bar minimization.
- [`TabBarMinimizeBehavior`](tabbarminimizebehavior.md) — A behavior that determines when a tab bar minimizes.
- [`TabViewBottomAccessoryPlacement`](tabviewbottomaccessoryplacement.md) — A placement of the bottom accessory in a tab view. You can use this to adjust the content of the accessory view based on the placement.
