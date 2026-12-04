---
title: "NSPersistentHistoryChangeRequest"
path: /documentation/coredata/nspersistenthistorychangerequest
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryChangeRequest

*Class*

A request to fetch or purge persistent history.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSPersistentHistoryChangeRequest
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## Topics

### Configuring the Request

- [`fetchRequest`](nspersistenthistorychangerequest/fetchrequest.md) — The specified fetch request, when retrieving history.
- [`resultType`](nspersistenthistorychangerequest/resulttype.md) — The type of result that this request returns.

### Getting the Token

- [`token`](nspersistenthistorychangerequest/token.md) — The specified token, when retrieving history defined by a token.

### Fetching History

- [`fetchHistory(after:)`](nspersistenthistorychangerequest/fetchhistory(after_)-qi5b~8d08df.md) — Retrieves history since a given date.
- [`fetchHistory(after:)`](nspersistenthistorychangerequest/fetchhistory(after_)-3rmfm~a76705.md) — Retrieves the request history after a given token.
- [`fetchHistory(after:)`](nspersistenthistorychangerequest/fetchhistory(after_)-9cuj5~97503b.md) — Retrieves history since a given transaction.
- [`fetchHistory(withFetch:)`](nspersistenthistorychangerequest/fetchhistory(withfetch_)~a783b8.md) — Retrieves history based on a fetch request.

### Purging History

- [`deleteHistory(before:)`](nspersistenthistorychangerequest/deletehistory(before_)-7t2th~e16dc4.md) — Purges history older than a given date.
- [`deleteHistory(before:)`](nspersistenthistorychangerequest/deletehistory(before_)-5kghb~ae83ba.md) — Purges history older than that defined by a given token.
- [`deleteHistory(before:)`](nspersistenthistorychangerequest/deletehistory(before_)-9l06p~d80fef.md) — Purges history older than a given transaction.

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

### Requesting History

- [`NSPersistentHistoryResult`](nspersistenthistoryresult.md) — The result of a request to fetch persistent history.
