---
title: "startSpotlightIndexing()"
path: /documentation/coredata/nscoredatacorespotlightdelegate/startspotlightindexing()
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate/startspotlightindexing()
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+"
---

# startSpotlightIndexing()

*Instance Method*

Starts the indexing of the store’s entities.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+

```swift
func startSpotlightIndexing()
```

## Discussion

After you call this method, the delegate posts a notification whenever the index changes. The type of notification is [`indexDidUpdateNotification`](indexdidupdatenotification.md), and its `userInfo` dictionary contains the keys [`NSStoreUUIDKey`](../nsstoreuuidkey.md) and [`NSPersistentHistoryTokenKey`](../nspersistenthistorytokenkey.md).

## See Also

### Managing the Index

- [`attributeSet(for:)`](attributeset(for_)~6e6c6e.md) — Returns the searchable attributes for the specified managed object.
- [`deleteSpotlightIndex(completionHandler:)`](deletespotlightindex(completionhandler_)~33e927.md) — Deletes all searchable items from the configured index.
- [`stopSpotlightIndexing()`](stopspotlightindexing().md) — Stops the indexing of the store’s entities.
