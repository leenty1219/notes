---
title: "NSAsynchronousFetchResult"
path: /documentation/coredata/nsasynchronousfetchresult
url: https://developer.apple.com/documentation/coredata/nsasynchronousfetchresult
kind: class
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSAsynchronousFetchResult

*Class*

A fetch result object that encompasses the response from an executed asynchronous fetch request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSAsynchronousFetchResult<ResultType> where ResultType : NSFetchRequestResult
```

## Topics

### Getting Information About a Result

- [`fetchRequest`](nsasynchronousfetchresult/fetchrequest.md) — The underlying fetch request that was executed.
- [`finalResult`](nsasynchronousfetchresult/finalresult.md) — The results that were received from the fetch request.

## Relationships

### Inherits From

- [`NSPersistentStoreAsynchronousResult`](nspersistentstoreasynchronousresult.md) — A concrete class used to represent the results of an asynchronous request.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Fetch requests

- [`NSFetchRequest`](nsfetchrequest.md) — A description of search criteria used to retrieve data from a persistent store.
- [`NSAsynchronousFetchRequest`](nsasynchronousfetchrequest.md) — A fetch request that retrieves results asynchronously and supports progress notification.
- [`NSFetchedResultsController`](nsfetchedresultscontroller.md) — A controller that you use to manage the results of a Core Data fetch request and to display data to the user.
