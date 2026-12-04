---
title: "NSAsynchronousFetchRequest"
path: /documentation/coredata/nsasynchronousfetchrequest
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchrequest
kind: class
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSAsynchronousFetchRequest

*Class*

A fetch request that retrieves results asynchronously and supports progress notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSAsynchronousFetchRequest<ResultType> where ResultType : NSFetchRequestResult
```

## Topics

### Initializing a Request

- [`init(fetchRequest:completionBlock:)`](nsasynchronousfetchrequest/init(fetchrequest_completionblock_)~471901.md) — Initializes a new asynchronous fetch request configured with the provided fetch request and completion block.

### Preparing a Request

- [`completionBlock`](nsasynchronousfetchrequest/completionblock.md) — The block that is executed when the fetch request has completed.
- [`estimatedResultCount`](nsasynchronousfetchrequest/estimatedresultcount.md) — A configuration parameter that assists Core Data with scheduling the asynchronous fetch request.
- [`fetchRequest`](nsasynchronousfetchrequest/fetchrequest.md) — The underlying fetch request that is executed asynchronously.

## Relationships

### Inherits From

- [`NSPersistentStoreRequest`](nspersistentstorerequest.md) — Criteria used to retrieve data from or save data to a persistent store.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fetch requests

- [`NSFetchRequest`](nsfetchrequest.md) — A description of search criteria used to retrieve data from a persistent store.
- [`NSAsynchronousFetchResult`](nsasynchronousfetchresult.md) — A fetch result object that encompasses the response from an executed asynchronous fetch request.
- [`NSFetchedResultsController`](nsfetchedresultscontroller.md) — A controller that you use to manage the results of a Core Data fetch request and to display data to the user.
