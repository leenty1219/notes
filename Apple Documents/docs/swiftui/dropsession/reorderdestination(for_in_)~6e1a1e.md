---
title: "reorderDestination(for:in:)"
path: /documentation/swiftui/dropsession/reorderdestination(for:in:)
url: https://developer.apple.com/documentation/swiftui/dropsession/reorderdestination(for:in:)
kind: method
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# reorderDestination(for:in:)

*Instance Method*

Provides the destination value of a reordering operation that occurred in the container associated with this drop destination modifier.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
nonisolated func reorderDestination<Item, CollectionID>(for item: Item.Type, in collectionID: CollectionID.Type = ReorderableSingleCollectionIdentifier.self) -> ReorderDifference<Item.ID, CollectionID>.Destination? where Item : Identifiable
```

## Parameters

- `item`: The type of reorderable items in the container.
- `collectionID`: The identifier type for collections in your container.

## Mentioned in

- [Reordering items in lists, stacks, grids, and custom layouts](../reordering-items-in-lists-stacks-grids-and-custom-layouts.md)

## Discussion

Use the `ItemID` and `CollectionID` types of your [`reorderContainer(for:in:isEnabled:move:)`](../view/reordercontainer(for_in_isenabled_move_)~03a5f7.md) modifier to look up the destination value.

This value can be `nil`, if the container was unable to determine a placement for the items. This can happen if someone drags items into the destination but does not interact with any of the container items to determine a concrete position. You should still accept these items into the container. The following example demonstrates appending those values to the end of the collection:

```swift
struct ContentView: View {
    @State private var contacts: [Contact] = []

    var body: some View {
        VStack {
            ForEach(contacts) { contact in
                ContactView(contact)
            }
            .reorderable()
        }
        .reorderContainer(for: Contact.ID.self) { difference in
            apply(difference: difference)
        }
        .dragContainer(for: Contact.self) { itemID in
            contacts.first { $0.id == itemID }.map { [$0] } ?? []
        }
        .dropDestination(for: Contact.self) { items, session in
            if let destinationIndex = session.reorderDestination(
                for: Contact.ID.self)?.index(in: contacts)
            {
                contacts.insert(
                    contentsOf: items, at: destinationIndex)
            } else {
                contacts.append(contentsOf: items)
            }
        }
    }
}
```

## See Also

### Reordering items

- [Making a card game with drag, drop, and reordering in SwiftUI](../making-a-card-game-with-drag-drop-and-reordering-in-swiftui.md) — Move cards between positions in a card game using drag, drop, and reordering modifiers.
- [`reorderable()`](../dynamicviewcontent/reorderable().md) — Enables reordering of views from this content inside the scope of a reorderable container modifier.
- [`reorderable(collectionID:)`](../dynamicviewcontent/reorderable(collectionid_)~5576f3.md) — Enables reordering views from this content within and between sections in the scope of a reorderable container modifier.
- [`ReorderableSingleCollectionIdentifier`](../reorderablesinglecollectionidentifier.md) — An opaque, empty type used to identify reorderable containers and modifiers with only a single collection.
- [`reorderContainer(for:isEnabled:move:)`](../view/reordercontainer(for_isenabled_move_)~49ba22.md) — Defines a container of reorderable views.
- [`reorderContainer(for:in:isEnabled:move:)`](../view/reordercontainer(for_in_isenabled_move_)~03a5f7.md) — Defines a container of reorderable views, with a type you specify to identify sections.
- [`reorderContainer(for:itemID:isEnabled:move:)`](../view/reordercontainer(for_itemid_isenabled_move_)~224b20.md) — Defines a container of reorderable views, with a type and keypath you specify to identify items.
- [`reorderContainer(for:itemID:in:isEnabled:move:)`](../view/reordercontainer(for_itemid_in_isenabled_move_)~3ef77a.md) — Defines a container of reorderable views, with a type and keypath you use to identify items and a type you use to identify collections.
- [`reorderDestination(for:itemID:in:)`](reorderdestination(for_itemid_in_)~302051.md) — Provides the destination value of a reordering operation that occurred in the container associated with this drop destination modifier.
- [`ReorderDifference`](../reorderdifference.md) — The difference that a reordering operation produces.
