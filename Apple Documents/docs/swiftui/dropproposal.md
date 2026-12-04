---
title: "DropProposal"
path: /documentation/swiftui/dropproposal
url: https://developer.apple.com/documentation/swiftui/dropproposal
kind: struct
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# DropProposal

*Structure*

The behavior of a drop.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
struct DropProposal
```

## Topics

### Creating a drop proposal

- [`init(operation:)`](dropproposal/init(operation_)~c0be1d.md)
- [`operation`](dropproposal/operation.md) — The drop operation that the drop proposes to perform.

### Initializers

- [`init(withinApplication:outsideApplication:)`](dropproposal/init(withinapplication_outsideapplication_)~4ac813.md)

### Instance Properties

- [`operationOutsideApplication`](dropproposal/operationoutsideapplication.md) — The drop operation for drops outside the source application.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Moving items using item providers

- [`itemProvider(_:)`](view/itemprovider(__)~91d8e9.md) — Provides a closure that vends the drag representation to be used for a particular data element.
- [`onDrag(_:preview:)`](view/ondrag(__preview_)~4691b8.md) — Activates this view as the source of a drag and drop operation.
- [`onDrag(_:)`](view/ondrag(__)~a82e53.md) — Activates this view as the source of a drag and drop operation.
- [`onDrop(of:isTargeted:perform:)`](view/ondrop(of_istargeted_perform_)~592aea.md) — Defines the destination of a drag-and-drop operation that handles the dropped content with a closure that you specify.
- [`onDrop(of:delegate:)`](view/ondrop(of_delegate_)~b0305b.md) — Defines the destination of a drag and drop operation using behavior controlled by the delegate that you provide.
- [`DropDelegate`](dropdelegate.md) — An interface that you implement to interact with a drop operation in a view modified to accept drops.
- [`DropOperation`](dropoperation.md) — Operation types that determine how a drag and drop session resolves when the user drops a drag item.
- [`DropInfo`](dropinfo.md) — The current state of a drop.
