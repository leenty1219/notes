---
title: "DefaultToolbarItem"
path: /documentation/swiftui/defaulttoolbaritem
url: https://developer.apple.com/documentation/swiftui/defaulttoolbaritem
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# DefaultToolbarItem

*Structure*

A toolbar item that represents a system component.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
nonisolated struct DefaultToolbarItem
```

## Overview

Place this item in your toolbar to control where the system-provided item, like search, will be positioned.

## Topics

### Initializers

- [`init(kind:placement:)`](defaulttoolbaritem/init(kind_placement_)~039993.md) — Creates a system-defined toolbar item from a `ToolbarDefaultItemKind` at the given `placement`.

## Relationships

### Conforms To

- [`ToolbarContent`](toolbarcontent.md) — Conforming types represent items that can be placed in various locations in a toolbar.

## See Also

### Populating a toolbar

- [`toolbar(content:)`](view/toolbar(content_)~ac7317.md) — Populates the toolbar or navigation bar with the specified items.
- [`ToolbarItem`](toolbaritem.md) — A model that represents an item which can be placed in the toolbar or navigation bar.
- [`ToolbarItemGroup`](toolbaritemgroup.md) — A model that represents a group of `ToolbarItem`s which can be placed in the toolbar or navigation bar.
- [`ToolbarItemPlacement`](toolbaritemplacement.md) — A structure that defines the placement of a toolbar item.
- [`toolbarOverflowMenu(content:)`](view/toolbaroverflowmenu(content_)~ae606f.md) — Configures the overflow menu of a toolbar.
- [`ToolbarOverflowMenu`](toolbaroverflowmenu.md) — The overflow menu of a toolbar.
- [`ToolbarContent`](toolbarcontent.md) — Conforming types represent items that can be placed in various locations in a toolbar.
- [`ToolbarContentBuilder`](toolbarcontentbuilder.md) — Constructs a toolbar item set from multi-expression closures.
- [`ToolbarSpacer`](toolbarspacer.md) — A standard space item in toolbars.
