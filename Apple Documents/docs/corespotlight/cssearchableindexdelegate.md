---
title: "CSSearchableIndexDelegate"
path: /documentation/corespotlight/cssearchableindexdelegate
url: https://developer.apple.com/documentation/corespotlight/cssearchableindexdelegate
kind: protocol
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSSearchableIndexDelegate

*Protocol*

A protocol that defines methods a delegate object or app extension uses to handle communication from the on-device index.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
protocol CSSearchableIndexDelegate : NSObjectProtocol
```

## Mentioned in

- [Regenerating your app’s indexes on demand](regenerating-your-app-s-indexes-on-demand.md)

## Overview

The `CSSearchableIndexDelegate` protocol defines methods that a delegate object or an app extension can use to handle communication from the on-device index. Apps that are long-running or that perform batch updates to the index should implement the required methods of this protocol in either a delegate object or an app extension.

The index delegate methods are called when there is an issue with the index and more information is needed from an app. For example, the methods can be called when the entire index is lost or there was a failure to process data for some identifiers.

## Topics

### Updating the index

- [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](cssearchableindexdelegate/searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) — Tells the delegate to reindex all searchable data and clear all local state information.
- [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](cssearchableindexdelegate/searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) — Tells the delegate to reindex the searchable items associated with the specified identifiers.
- [`searchableItemsDidUpdate(_:)`](cssearchableindexdelegate/searchableitemsdidupdate(__)~a71c23.md) — Tells the delegate that the framework updated the specified items.

### Providing data for an item

- [`searchableItems(forIdentifiers:searchableItemsHandler:)`](cssearchableindexdelegate/searchableitems(foridentifiers_searchableitemshandler_)~a70006.md) — Requests that the delegate provide searchable items for the provided identifiers.
- [`searchableItems(forIdentifiers:protectionClass:searchableItemsHandler:)`](cssearchableindexdelegate/searchableitems(foridentifiers_protectionclass_searchableitemshandler_)~60b353.md)
- [`data(for:itemIdentifier:typeIdentifier:)`](cssearchableindexdelegate/data(for_itemidentifier_typeidentifier_)~8097a9.md) — Returns the data for the requested item during a drag-and-drop operation.
- [`fileURL(for:itemIdentifier:typeIdentifier:inPlace:)`](cssearchableindexdelegate/fileurl(for_itemidentifier_typeidentifier_inplace_)~fb71d0.md) — Returns a file URL for the requested item during a drag-and-drop operation.

### Monitoring Spotlight status

- [`searchableIndexDidThrottle(_:)`](cssearchableindexdelegate/searchableindexdidthrottle(__)~58f5f8.md) — Tells the delegate that indexing is being throttled.
- [`searchableIndexDidFinishThrottle(_:)`](cssearchableindexdelegate/searchableindexdidfinishthrottle(__)~4a9c2b.md) — Tells the delegate that the index throttling has finished.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`CSIndexExtensionRequestHandler`](csindexextensionrequesthandler.md) — An interface that implements an index-maintenance app extension.

## See Also

### Indexes

- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md) — Summarize mail, message, and audio transcripts or assess the priority of mail and messages using Spotlight and Apple Intelligence.
- [`CSSearchableIndex`](cssearchableindex.md) — An on-device index for your app’s searchable content.
- [`CSSearchableIndexDescription`](cssearchableindexdescription.md)
