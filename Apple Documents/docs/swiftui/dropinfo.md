---
title: "DropInfo"
path: /documentation/swiftui/dropinfo
url: https://developer.apple.com/documentation/swiftui/dropinfo
kind: struct
module: SwiftUI
platforms: "iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+"
---

# DropInfo

*Structure*

The current state of a drop.

**Availability:** iOS 13.4+, iPadOS 13.4+, Mac Catalyst 13.4+, macOS 10.15+, visionOS 1.0+

```swift
struct DropInfo
```

## Topics

### Getting the drop location

- [`location`](dropinfo/location.md) — The location of the drag in the coordinate space of the drop view.

### Checking for items

- [`hasItemsConforming(to:)`](dropinfo/hasitemsconforming(to_)-47irh~3f93ba.md) — Indicates whether at least one item conforms to at least one of the specified uniform type identifiers.
- [`itemProviders(for:)`](dropinfo/itemproviders(for_)-93409~6833f5.md) — Finds item providers that conform to at least one of the specified uniform type identifiers.

### Deprecated symbols

- [`hasItemsConforming(to:)`](dropinfo/hasitemsconforming(to_)-4qeez~c07607.md) — Returns whether at least one item conforms to at least one of the specified uniform type identifiers. *(deprecated)*
- [`itemProviders(for:)`](dropinfo/itemproviders(for_)-b6fo~a4ece2.md) — Returns an array of items that each conform to at least one of the specified uniform type identifiers. *(deprecated)*

### Instance Methods

- [`hasItemsConforming(to:)`](dropinfo/hasitemsconforming(to_)~0a6464.md) — Indicates whether at least one item conforms to at least one of the specified uniform type identifiers.
- [`itemProviders(for:)`](dropinfo/itemproviders(for_)~936fb2.md) — Finds item providers that conform to at least one of the specified uniform type identifiers.

## See Also

### Moving items using item providers

- [`itemProvider(_:)`](view/itemprovider(__)~91d8e9.md) — Provides a closure that vends the drag representation to be used for a particular data element.
- [`onDrag(_:preview:)`](view/ondrag(__preview_)~4691b8.md) — Activates this view as the source of a drag and drop operation.
- [`onDrag(_:)`](view/ondrag(__)~a82e53.md) — Activates this view as the source of a drag and drop operation.
- [`onDrop(of:isTargeted:perform:)`](view/ondrop(of_istargeted_perform_)~592aea.md) — Defines the destination of a drag-and-drop operation that handles the dropped content with a closure that you specify.
- [`onDrop(of:delegate:)`](view/ondrop(of_delegate_)~b0305b.md) — Defines the destination of a drag and drop operation using behavior controlled by the delegate that you provide.
- [`DropDelegate`](dropdelegate.md) — An interface that you implement to interact with a drop operation in a view modified to accept drops.
- [`DropProposal`](dropproposal.md) — The behavior of a drop.
- [`DropOperation`](dropoperation.md) — Operation types that determine how a drag and drop session resolves when the user drops a drag item.
