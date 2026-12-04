---
title: "CSSearchableIndex"
path: /documentation/corespotlight/cssearchableindex
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex
kind: class
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# CSSearchableIndex

*Class*

An on-device index for your app’s searchable content.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
class CSSearchableIndex
```

## Mentioned in

- [Adding your app’s content to Spotlight indexes](adding-your-app-s-content-to-spotlight-indexes.md)
- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md)

## Overview

A `CSSearchableIndex` object manages an on-device index for your app’s searchable content. To make your app’s content searchable, create one or more [`CSSearchableItem`](cssearchableitem.md) objects for your content and add those items to the index. If your app defines [`AppEntity`](../appintents/appentity.md) types, you can also index those types directly or associate them with your [`CSSearchableItem`](cssearchableitem.md) objects. When you execute a query, Core Spotlight searches your indexes for the requested information and returns the results to your code.

Create custom `CSSearchableIndex` objects in your production code to store your app’s content, instead of using the default index. Custom indexes support data protection, which allows you to encrypt your data and protect it from unauthorized access. Custom indexes also support batch operations, which allow you to index large amounts of data more efficiently and with less risk. For example, you can add custom state information to each batch operation to make it easier to restart the indexing process if your app or app extension crashes. Use the default index only during testing or prototyping of your features.

Modify a `CSSearchableIndex` object from only one thread or task at a time, and modify it only from your signed app or app extension. It’s a programming error to access a custom index from multiple threads simultaneously or from an unsigned bundle. When performing batch updates on an index, start each new batch operation only after calling the [`endBatch(withClientState:completionHandler:)`](cssearchableindex/endbatch(withclientstate_completionhandler_)~5e5585.md) or [`endIndexBatch(expectedClientState:newClientState:completionHandler:)`](cssearchableindex/endindexbatch(expectedclientstate_newclientstate_completionhandler_)~8c15d2.md) method of the previous batch operation.

> **Note**
>
> If your app creates [`NSUserActivity`](../foundation/nsuseractivity.md) objects, set the [`isEligibleForSearch`](../foundation/nsuseractivity/iseligibleforsearch.md) property of those objects to `true` if you want them to appear in search results.

## Topics

### Creating an index

- [`default()`](cssearchableindex/default().md) — Returns the default on-device index.
- [`init(name:)`](cssearchableindex/init(name_)~532708.md) — Returns an on-device index with the specified name.
- [`init(name:protectionClass:)`](cssearchableindex/init(name_protectionclass_)~28c89f.md) — Returns an on-device index with the specified name and data protection class.

### Determining if indexing is available

- [`isIndexingAvailable()`](cssearchableindex/isindexingavailable().md) — Returns a Boolean value that indicates whether indexing is available on the current device.

### Responding to index-related changes

- [`CSSearchableIndexDelegate`](cssearchableindexdelegate.md) — A protocol that defines methods a delegate object or app extension uses to handle communication from the on-device index.
- [`indexDelegate`](cssearchableindex/indexdelegate.md) — The delegate object that can handle index-management tasks.

### Managing items in an index

- [`indexSearchableItems(_:completionHandler:)`](cssearchableindex/indexsearchableitems(__completionhandler_)~eac5b6.md) — Adds or updates items in the index.
- [`deleteAllSearchableItems(completionHandler:)`](cssearchableindex/deleteallsearchableitems(completionhandler_)~e38317.md) — Deletes all searchable items from the index.
- [`deleteSearchableItems(withDomainIdentifiers:completionHandler:)`](cssearchableindex/deletesearchableitems(withdomainidentifiers_completionhandler_)~778df3.md) — Removes from the index all searchable items associated with the specified domain.
- [`deleteSearchableItems(withIdentifiers:completionHandler:)`](cssearchableindex/deletesearchableitems(withidentifiers_completionhandler_)~10759b.md) — Removes from the index all items with the specified identifiers.

### Indexing app entities

- [`indexAppEntities(_:priority:)`](cssearchableindex/indexappentities(__priority_)~4a09a2.md) — Indexes one or more app entities and assigns an optional priority to them.
- [`deleteAppEntities(ofType:)`](cssearchableindex/deleteappentities(oftype_)~362a7d.md) — Deletes all app entities of the specified type from the current index.
- [`deleteAppEntities(identifiedBy:ofType:)`](cssearchableindex/deleteappentities(identifiedby_oftype_)~cdb9a7.md) — Deletes entities with the specified identifiers and type from the current index.

### Batching index updates

- [`beginBatch()`](cssearchableindex/beginbatch().md) — Begins a batch of updates to an index.
- [`endBatch(withClientState:completionHandler:)`](cssearchableindex/endbatch(withclientstate_completionhandler_)~5e5585.md) — Ends a batch of index updates and stores the specified state information.
- [`endIndexBatch(expectedClientState:newClientState:completionHandler:)`](cssearchableindex/endindexbatch(expectedclientstate_newclientstate_completionhandler_)~8c15d2.md) — Ends a batch of index updates and stores the specified state information.
- [`fetchLastClientState(completionHandler:)`](cssearchableindex/fetchlastclientstate(completionhandler_)~0332aa.md) — Fetches the app’s most recent client state information asynchronously.

### Handling drag and drop content

- [`fetchData(forBundleIdentifier:itemIdentifier:contentType:completionHandler:)`](cssearchableindex/fetchdata(forbundleidentifier_itemidentifier_contenttype_completionhandler_)~9355c1.md) — Fetches data from an external provider.

### Getting the protection class

- [`protectionClass`](cssearchableindex/protectionclass.md)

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

### Indexes

- [Generating summary and priority data for indexed items](generating-summary-and-priority-data-for-indexed-items.md) — Summarize mail, message, and audio transcripts or assess the priority of mail and messages using Spotlight and Apple Intelligence.
- [`CSSearchableIndexDelegate`](cssearchableindexdelegate.md) — A protocol that defines methods a delegate object or app extension uses to handle communication from the on-device index.
- [`CSSearchableIndexDescription`](cssearchableindexdescription.md)
