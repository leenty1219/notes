---
title: "Bringing robust navigation structure to your SwiftUI app"
path: /documentation/swiftui/bringing-robust-navigation-structure-to-your-swiftui-app
url: https://developer.apple.com/documentation/swiftui/bringing-robust-navigation-structure-to-your-swiftui-app
kind: sampleCode
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, Xcode 16.0+"
---

# Bringing robust navigation structure to your SwiftUI app

*Sample Code*

Use navigation links, stacks, destinations, and paths to provide a streamlined experience for all platforms, as well as behaviors such as deep linking and state restoration.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, Xcode 16.0+

## Overview

> **Note**
>
> This sample code project is associated with WWDC22 session [10054: The SwiftUI cookbook for navigation](https://developer.apple.com/wwdc22/10054/).

## See Also

### Presenting views in columns

- [Migrating to new navigation types](migrating-to-new-navigation-types.md) — Improve navigation behavior in your app by replacing navigation views with navigation stacks and navigation split views.
- [`NavigationSplitView`](navigationsplitview.md) — A view that presents views in two or three columns, where selections in leading columns control presentations in subsequent columns.
- [`navigationSplitViewStyle(_:)`](view/navigationsplitviewstyle(__)~cd5d29.md) — Sets the style for navigation split views within this view.
- [`navigationSplitViewColumnWidth(_:)`](view/navigationsplitviewcolumnwidth(__)~8ce86c.md) — Sets a fixed, preferred width for the column containing this view.
- [`navigationSplitViewColumnWidth(min:ideal:max:)`](view/navigationsplitviewcolumnwidth(min_ideal_max_)~9d67d9.md) — Sets a flexible, preferred width for the column containing this view.
- [`NavigationSplitViewVisibility`](navigationsplitviewvisibility.md) — The visibility of the leading columns in a navigation split view.
- [`NavigationLink`](navigationlink.md) — A view that controls a navigation presentation.
- [`NavigationView`](navigationview.md) — A view for presenting a stack of views that represents a visible path in a navigation hierarchy. *(deprecated)*
