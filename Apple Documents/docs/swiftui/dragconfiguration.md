---
title: "DragConfiguration"
path: /documentation/swiftui/dragconfiguration
url: https://developer.apple.com/documentation/swiftui/dragconfiguration
kind: struct
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# DragConfiguration

*Structure*

The behavior of the drag, proposed by the dragging source. A value that describes the drag operations a drag source supports.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
struct DragConfiguration
```

## Overview

Pass a `DragConfiguration` to the [`dragConfiguration(_:)`](view/dragconfiguration(__)~9c1e0d.md) modifier to declare which operations — copy, move, or delete — a view supports when it is dragged.

### Opting in to move

By default, only copy is allowed. To support drag-to-move, where the source item is removed after a successful drop, initialize with `allowMove: true`:

```swift
.dragConfiguration(DragConfiguration(allowMove: true))
```

On macOS, users can override the proposed operation during a drag by holding modifier keys:

- **⌥ (Option)** proposes copy.
- **⌘ (Command)** proposes move.
- **⌥ + ⌘** proposes alias.

Modifier keys only take effect when the source supports the corresponding operation. For example, holding ⌘ has no effect unless `allowMove` is `true`.

### Responding to the performed operation

`DragConfiguration` communicates *suggested* operations to drop destinations, but each destination chooses which operation to perform. To detect which operation was ultimately performed — for example, to remove the source item after a successful move — observe the drag session using [`onDragSessionUpdated(_:)`](view/ondragsessionupdated(__)~116fb1.md):

```swift
.dragConfiguration(DragConfiguration(allowMove: true))
.onDragSessionUpdated { session in
    if session.phase == .ended(.move) {
        removeItem()
    }
}
```

> **See Also**
>
> [`dragConfiguration(_:)`](view/dragconfiguration(__)~9c1e0d.md), [`onDragSessionUpdated(_:)`](view/ondragsessionupdated(__)~116fb1.md), [`suggestedOperations`](dropsession/suggestedoperations.md)

## Topics

### Structures

- [`DragConfiguration.OperationsOutsideApp`](dragconfiguration/operationsoutsideapp-swift.struct.md) — Describes the suggested drag operations to other applications.
- [`DragConfiguration.OperationsWithinApp`](dragconfiguration/operationswithinapp-swift.struct.md) — Describes the drag operations suggested to destinations within the app.

### Initializers

- [`init(allowMove:)`](dragconfiguration/init(allowmove_)~9802e5.md) — Creates a drag configuration that can support drag-to-move in addition to drag-to-copy.
- [`init(allowMove:allowDelete:)`](dragconfiguration/init(allowmove_allowdelete_)~5dd34e.md) — Creates a drag configuration that can support drag-to-move and drag-to-delete in addition to drag-to-copy.
- [`init(operationsWithinApp:operationsOutsideApp:)`](dragconfiguration/init(operationswithinapp_operationsoutsideapp_)~a25d25.md) — Creates a default drag configuration with operation `.copy` support for drags within the application and to other applications.

### Instance Properties

- [`operationsOutsideApp`](dragconfiguration/operationsoutsideapp-swift.property.md) — The operations suggested by the drag source for drags to other applications.
- [`operationsWithinApp`](dragconfiguration/operationswithinapp-swift.property.md) — The operations suggested by the drag source for drags within the application.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Configuring drag-and-drop behavior

- [`dragConfiguration(_:)`](view/dragconfiguration(__)~9c1e0d.md) — Configures a drag session.
- [`dropConfiguration(_:)`](view/dropconfiguration(__)~9bfa14.md) — Configures a drop session.
- [`DropConfiguration`](dropconfiguration.md) — Describes the behavior of the drop.
- [`dragContainer(for:in:_:)`](view/dragcontainer(for_in___)~c59f15.md) — A container with draggable views where the drag payload is based on multiple identifiers of dragged items.
- [`dragContainer(for:itemID:in:_:)`](view/dragcontainer(for_itemid_in___)~8ac5a9.md) — A container with draggable views.
- [`dragContainerSelection(_:containerNamespace:)`](view/dragcontainerselection(__containernamespace_)~da89e7.md) — Provides multiple item selection support for drag containers.
