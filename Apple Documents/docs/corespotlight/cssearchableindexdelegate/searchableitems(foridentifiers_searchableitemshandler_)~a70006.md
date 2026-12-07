---
title: "searchableItems(forIdentifiers:searchableItemsHandler:)"
path: /documentation/corespotlight/cssearchableindexdelegate/searchableitems(foridentifiers:searchableitemshandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate/searchableitems(foridentifiers:searchableitemshandler:)
kind: method
module: Core Spotlight
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# searchableItems(forIdentifiers:searchableItemsHandler:)

*Instance Method*

Requests that the delegate provide searchable items for the provided identifiers.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
optional func searchableItems(forIdentifiers identifiers: [String], searchableItemsHandler: @escaping @Sendable ([CSSearchableItem]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
optional func searchableItems(forIdentifiers identifiers: [String]) async -> [CSSearchableItem]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `identifiers`: An array of strings that represent the identifiers.
- `searchableItemsHandler`: A method the framework calls that provides an array of [`CSSearchableItem`](../cssearchableitem.md) objects.

## Discussion

Use this method to provide the framework with a list of identifiers to search for.

## See Also

### Providing data for an item

- [`searchableItems(forIdentifiers:protectionClass:searchableItemsHandler:)`](searchableitems(foridentifiers_protectionclass_searchableitemshandler_)~60b353.md)
- [`data(for:itemIdentifier:typeIdentifier:)`](data(for_itemidentifier_typeidentifier_)~8097a9.md) — Returns the data for the requested item during a drag-and-drop operation.
- [`fileURL(for:itemIdentifier:typeIdentifier:inPlace:)`](fileurl(for_itemidentifier_typeidentifier_inplace_)~fb71d0.md) — Returns a file URL for the requested item during a drag-and-drop operation.
