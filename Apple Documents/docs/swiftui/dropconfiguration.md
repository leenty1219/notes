---
title: "DropConfiguration"
path: /documentation/swiftui/dropconfiguration
url: https://developer.apple.com/documentation/swiftui/dropconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DropConfiguration

*Structure*

Describes the behavior of the drop.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct DropConfiguration
```

## Topics

### Initializers

- [`init(operation:)`](dropconfiguration/init(operation_)~c0be1d.md) — Creates a configuration value with the operation chosen by the drop destination.
- [`init(operation:destination:)`](dropconfiguration/init(operation_destination_)~c13c10.md) — Creates a drop configuration with the provided operation and reorder destination.

### Instance Properties

- [`acceptedItemCount`](dropconfiguration/accepteditemcount.md) — Specifies the number of items that the drop side wants to accept.
- [`operation`](dropconfiguration/operation.md) — The drop operation that the drop chooses to perform.

## See Also

### Configuring drag-and-drop behavior

- [`dragConfiguration(_:)`](view/dragconfiguration(__)~9c1e0d.md) — Configures a drag session.
- [`DragConfiguration`](dragconfiguration.md) — The behavior of the drag, proposed by the dragging source. A value that describes the drag operations a drag source supports.
- [`dropConfiguration(_:)`](view/dropconfiguration(__)~9bfa14.md) — Configures a drop session.
- [`dragContainer(for:in:_:)`](view/dragcontainer(for_in___)~c59f15.md) — A container with draggable views where the drag payload is based on multiple identifiers of dragged items.
- [`dragContainer(for:itemID:in:_:)`](view/dragcontainer(for_itemid_in___)~8ac5a9.md) — A container with draggable views.
- [`dragContainerSelection(_:containerNamespace:)`](view/dragcontainerselection(__containernamespace_)~da89e7.md) — Provides multiple item selection support for drag containers.
