---
title: "ContentToolbarPlacement"
path: /documentation/swiftui/contenttoolbarplacement
url: https://developer.apple.com/documentation/swiftui/contenttoolbarplacement
kind: struct
module: SwiftUI
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+"
---

# ContentToolbarPlacement

*Structure*

A region of the interface that hosts its own toolbar content.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, tvOS 18.4+, visionOS 2.4+, watchOS 11.4+

```swift
struct ContentToolbarPlacement
```

## Overview

Some containers draw a bar that belongs to the container as a whole rather than to the view currently on screen, such as the sidebar of a [`TabView`](tabview.md) that uses the [`sidebarAdaptable`](tabviewstyle/sidebaradaptable.md) style. Pass a value of this type to [`contentToolbar(for:content:)`](view/contenttoolbar(for_content_)~79353a.md) to put items in one of those bars.

The following example adds a button to the sidebar of a tab view, where it stays put as someone moves between tabs:

```swift
TabView {
    Tab("Lights", systemImage: "lightbulb") {
        LightsView()
    }

    Tab("Locks", systemImage: "lock") {
        LocksView()
    }
}
.tabViewStyle(.sidebarAdaptable)
.contentToolbar(for: .tabViewSidebar) {
    ToolbarItem {
        DisconnectDevicesButton()
    }
}
```

Each placement accepts only some [`ToolbarItemPlacement`](toolbaritemplacement.md) values. Check the documentation of the placement you use before you rely on a position.

## Topics

### Type Properties

- [`tabViewSidebar`](contenttoolbarplacement/tabviewsidebar.md) — The tab view sidebar. This is present on certain platforms when using the `.sidebarAdaptable` tab view style.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting toolbar visibility

- [`toolbarVisibility(_:for:)`](view/toolbarvisibility(__for_)~38a884.md) — Specifies the visibility of a bar managed by SwiftUI.
- [`toolbarBackgroundVisibility(_:for:)`](view/toolbarbackgroundvisibility(__for_)~b3096c.md) — Specifies the preferred visibility of backgrounds on a bar managed by SwiftUI.
- [`ToolbarPlacement`](toolbarplacement.md) — The placement of a toolbar.
- [`toolbar(_:for:)`](view/toolbar(__for_)~41019e.md) — Specifies the visibility of a bar managed by SwiftUI.
