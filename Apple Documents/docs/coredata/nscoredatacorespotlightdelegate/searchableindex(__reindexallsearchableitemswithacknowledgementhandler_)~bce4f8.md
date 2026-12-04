---
title: "searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)"
path: /documentation/coredata/nscoredatacorespotlightdelegate/searchableindex(_:reindexallsearchableitemswithacknowledgementhandler:)
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/searchableindex(_:reindexallsearchableitemswithacknowledgementhandler:)
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)

*Instance Method*

Reindexes all searchable items and clears any local state.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
func searchableIndex(_ searchableIndex: CSSearchableIndex, reindexAllSearchableItemsWithAcknowledgementHandler acknowledgementHandler: @escaping () -> Void)
```

## Parameters

- `searchableIndex`: The index that requires reindexing.
- `acknowledgementHandler`: The handler to call when you finish saving client state information.

## Discussion

For more information, see [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](../../corespotlight/cssearchableindexdelegate/searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md).

## See Also

### Updating the Index

- [`indexDidUpdateNotification`](indexdidupdatenotification.md) — The notification the delegate posts after Spotlight updates the index.
- [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) — Reindexes the searchable items for the specified identifiers.
