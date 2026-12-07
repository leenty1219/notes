---
title: "deleteSearchableItems(withIdentifiers:completionHandler:)"
path: /documentation/corespotlight/cssearchableindex/deletesearchableitems(withidentifiers:completionhandler:)
url: https://developer.apple.com/documentation/corespotlight/cssearchableindex/deletesearchableitems(withidentifiers:completionhandler:)
kind: method
module: Core Spotlight
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+"
---

# deleteSearchableItems(withIdentifiers:completionHandler:)

*Instance Method*

Removes from the index all items with the specified identifiers.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+

```swift
func deleteSearchableItems(withIdentifiers identifiers: [String], completionHandler: (@Sendable ((any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

```swift
func deleteSearchableItems(withIdentifiers identifiers: [String]) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS*

## Parameters

- `identifiers`: An array of identifiers that specify the items to delete.
- `completionHandler`: The block that’s called when the data has been journaled by the index, which means that the index makes a note that it has to perform this operation. If the completion handler returns an error, it means that the data wasn’t journaled correctly and the client should retry the request.

  The block receives the following parameter:

  - **error**: If an error occurred, this parameter holds an error object that explains the error. Otherwise, the value of this parameter is `nil`.

## Discussion

> **Important**
>
>  You can call this method from synchronous code using a completion handler, as shown on this page, or you can call it as an asynchronous method that has the following declaration:
>
> ```swift
> func deleteSearchableItems(withIdentifiers identifiers: [String]) async throws
> ```
>
> For information about concurrency and asynchronous code in Swift, see [Calling Objective-C APIs Asynchronously](../../swift/calling-objective-c-apis-asynchronously.md).

The [`searchableIndex(_:reindexSearchableItemsWithIdentifiers:acknowledgementHandler:)`](../cssearchableindexdelegate/searchableindex(__reindexsearchableitemswithidentifiers_acknowledgementhandler_)~4c14fb.md) protocol method is called in the case that the journaling completed successfully, but the data was not able to be indexed for some reason.

## See Also

### Managing items in an index

- [`indexSearchableItems(_:completionHandler:)`](indexsearchableitems(__completionhandler_)~eac5b6.md) — Adds or updates items in the index.
- [`deleteAllSearchableItems(completionHandler:)`](deleteallsearchableitems(completionhandler_)~e38317.md) — Deletes all searchable items from the index.
- [`deleteSearchableItems(withDomainIdentifiers:completionHandler:)`](deletesearchableitems(withdomainidentifiers_completionhandler_)~778df3.md) — Removes from the index all searchable items associated with the specified domain.
