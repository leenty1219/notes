---
title: "NSCoreDataCoreSpotlightDelegate"
path: /documentation/coredata/nscoredatacorespotlightdelegate
url: https://developer.apple.com/documentation/coredata/nscoredatacorespotlightdelegate
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# NSCoreDataCoreSpotlightDelegate

*Class*

A set of methods that enable integration with Core Spotlight.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
class NSCoreDataCoreSpotlightDelegate
```

## Overview

> **Note**
>
>  Core Spotlight integration is only available for persistent stores that have a store type of [`sqlite`](nspersistentstore/storetype/sqlite.md), and which use persistent history tracking. For more information, see [Consuming relevant store changes](consuming-relevant-store-changes.md).

## Topics

### Creating a Core Spotlight Delegate

- [`init(forStoreWith:coordinator:)`](nscoredatacorespotlightdelegate/init(forstorewith_coordinator_)~c0c16e.md) — Creates a Core Spotlight delegate with the specified store description and coordinator.
- [`init(forStoreWith:model:)`](nscoredatacorespotlightdelegate/init(forstorewith_model_)~3e1ffe.md) — Creates a Core Spotlight delegate with the specified store description and managed object model. *(deprecated)*

### Configuring the Index

- [`isIndexingEnabled`](nscoredatacorespotlightdelegate/isindexingenabled.md) — A Boolean value that indicates whether Core Data is currently updating the Core Spotlight index with the persistent store’s entities.
- [`domainIdentifier()`](nscoredatacorespotlightdelegate/domainidentifier().md) — Returns the domain identifier.
- [`indexName()`](nscoredatacorespotlightdelegate/indexname().md) — Returns the index’s name.

### Managing the Index

- [`attributeSet(for:)`](nscoredatacorespotlightdelegate/attributeset(for_)~6e6c6e.md) — Returns the searchable attributes for the specified managed object.
- [`deleteSpotlightIndex(completionHandler:)`](nscoredatacorespotlightdelegate/deletespotlightindex(completionhandler_)~33e927.md) — Deletes all searchable items from the configured index.
- [`startSpotlightIndexing()`](nscoredatacorespotlightdelegate/startspotlightindexing().md) — Starts the indexing of the store’s entities.
- [`stopSpotlightIndexing()`](nscoredatacorespotlightdelegate/stopspotlightindexing().md) — Stops the indexing of the store’s entities.

### Updating the Index

- [`indexDidUpdateNotification`](nscoredatacorespotlightdelegate/indexdidupdatenotification.md) — The notification the delegate posts after Spotlight updates the index.
- [`searchableIndex(_:reindexAllSearchableItemsWithAcknowledgementHandler:)`](nscoredatacorespotlightdelegate/searchableindex(__reindexallsearchableitemswithacknowledgementhandler_)~bce4f8.md) — Reindexes all searchable items and clears any local state.
- [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](nscoredatacorespotlightdelegate/searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) — Reindexes the searchable items for the specified identifiers.

### Structures

- [`NSCoreDataCoreSpotlightDelegate.IndexDidUpdateMessage`](nscoredatacorespotlightdelegate/indexdidupdatemessage.md) — Posted when the Core Spotlight index is updated on a private queue.

### Initializers

- [`init(forStoreWithDescription:coordinator:)`](nscoredatacorespotlightdelegate/init(forstorewithdescription_coordinator_)~4604b3.md)
- [`init(forStoreWithDescription:model:)`](nscoredatacorespotlightdelegate/init(forstorewithdescription_model_)~4365a6.md) *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Integrating with Spotlight

- [`NSCoreDataCoreSpotlightExporter`](nscoredatacorespotlightexporter.md) — The key you use to specify your Core Spotlight delegate.
- [Spotlight record keys](spotlight-record-keys.md) — The keys for the values that exist in Spotlight’s external record files.
- [Showcase App Data in Spotlight](showcase-app-data-in-spotlight.md) — Index app data so users can find it by using Spotlight search.
