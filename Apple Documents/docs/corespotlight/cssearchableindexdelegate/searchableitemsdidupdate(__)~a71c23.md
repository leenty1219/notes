---
title: "searchableItemsDidUpdate(_:)"
path: /documentation/corespotlight/cssearchableindexdelegate/searchableitemsdidupdate(_:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate/searchableitemsdidupdate(_:)
kind: method
module: Core Spotlight
platforms: "iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+"
---

# searchableItemsDidUpdate(_:)

*Instance Method*

Tells the delegate that the framework updated the specified items.

**Availability:** iOS 18.4+, iPadOS 18.4+, Mac Catalyst 18.4+, macOS 15.4+, visionOS 2.4+

```swift
optional func searchableItemsDidUpdate(_ items: [CSSearchableItem])
```

## Parameters

- `items`: The updated items.

## Mentioned in

- [Generating summary and priority data for indexed items](../generating-summary-and-priority-data-for-indexed-items.md)

## Discussion

When the system updates properties of your searchable item’s [`CSSearchableItemAttributeSet`](../cssearchableitemattributeset.md), it calls this method to notify you that the attributes changed. For example, it calls this method when summary or priority information from Apple Intelligence becomes available. For more information, see [Generating summary and priority data for indexed items](../generating-summary-and-priority-data-for-indexed-items.md).

## See Also

### Updating the index

- [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) — Tells the delegate to reindex all searchable data and clear all local state information.
- [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) — Tells the delegate to reindex the searchable items associated with the specified identifiers.
