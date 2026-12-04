---
title: "searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/searchableindex(_:reindexsearchableitemswithidentifiers:acknowledgementhandler:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/searchableindex(_:reindexsearchableitemswithidentifiers:acknowledgementhandler:)
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)

*Instance Method*

Reindexes the searchable items for the specified identifiers.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func searchableIndex(_ searchableIndex: CSSearchableIndex, reindexSearchableItemsWithIdentifiers identifiers: [String], acknowledgementHandler: @escaping () -> Void)
```

## Parameters

- `searchableIndex`: The index that contains the items that require reindexing.
- `identifiers`: An array of strings that identify the searchable items.
- `acknowledgementHandler`: The handler to call when you finish saving client state information.

## Discussion

For more information, see [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md).

## See Also

### Updating the Index

- [`indexDidUpdateNotification`](indexdidupdatenotification.md) — The notification the delegate posts after Spotlight updates the index.
- [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) — Reindexes all searchable items and clears any local state.
