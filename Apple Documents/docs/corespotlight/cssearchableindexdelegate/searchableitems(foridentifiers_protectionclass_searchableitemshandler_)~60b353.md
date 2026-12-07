---
title: "searchableItems(forIdentifiers:protectionClass:searchableItemsHandler:)"
path: /documentation/corespotlight/cssearchableindexdelegate/searchableitems(foridentifiers:protectionclass:searchableitemshandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate/searchableitems(foridentifiers:protectionclass:searchableitemshandler:)
kind: method
module: Core Spotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# searchableItems(forIdentifiers:protectionClass:searchableItemsHandler:)

*Instance Method*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
optional func searchableItems(forIdentifiers identifiers: [String], protectionClass: FileProtectionType, searchableItemsHandler: @escaping @Sendable ([CSSearchableItem]) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
optional func searchableItems(forIdentifiers identifiers: [String], protectionClass: FileProtectionType) async -> [CSSearchableItem]
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## See Also

### Providing data for an item

- [`searchableItems(forIdentifiers:searchableItemsHandler:)`](searchableitems(foridentifiers_searchableitemshandler_)~a70006.md) — Requests that the delegate provide searchable items for the provided identifiers.
- [`data(for:itemIdentifier:typeIdentifier:)`](data(for_itemidentifier_typeidentifier_)~8097a9.md) — Returns the data for the requested item during a drag-and-drop operation.
- [`fileURL(for:itemIdentifier:typeIdentifier:inPlace:)`](fileurl(for_itemidentifier_typeidentifier_inplace_)~fb71d0.md) — Returns a file URL for the requested item during a drag-and-drop operation.
