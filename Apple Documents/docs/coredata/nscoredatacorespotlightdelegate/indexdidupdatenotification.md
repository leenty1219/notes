---
title: "indexDidUpdateNotification"
path: /documentation/coredata/nscoredatacorespotlightdelegate/indexdidupdatenotification
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/indexdidupdatenotification
kind: property
module: Core Data
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS"
---

# indexDidUpdateNotification

*Type Property*

The notification the delegate posts after Spotlight updates the index.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS

```swift
static let indexDidUpdateNotification: Notification.Name
```

## Discussion

The notification’s `userInfo` dictionary contains the keys [`NSStoreUUIDKey`](../nsstoreuuidkey.md) and [`NSPersistentHistoryTokenKey`](../nspersistenthistorytokenkey.md).

## See Also

### Updating the Index

- [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) — Reindexes all searchable items and clears any local state.
- [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) — Reindexes the searchable items for the specified identifiers.
