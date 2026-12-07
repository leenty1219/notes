---
title: "NSPersistentHistoryResult"
path: /documentation/coredata/nspersistenthistoryresult
url: https://developer.apple.com/documentation/coredata/nspersistenthistoryresult
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryResult

*Class*

The result of a request to fetch persistent history.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSPersistentHistoryResult
```

## Mentioned in

- [Consuming relevant store changes](consuming-relevant-store-changes.md)

## Topics

### Inspecting History Results

- [`result`](nspersistenthistoryresult/result.md) — The result of the history request determined by the persistent history result type.
- [`resultType`](nspersistenthistoryresult/resulttype.md) — The type of result that the persistent history change request returns.
- [`NSPersistentHistoryResultType`](nspersistenthistoryresulttype.md) — The types of results from a persistent history change request.

## Relationships

### Inherits From

- [`NSPersistentStoreResult`](nspersistentstoreresult.md) — The abstract base class for results returned from a persistent store coordinator.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Requesting History

- [`NSPersistentHistoryChangeRequest`](nspersistenthistorychangerequest.md) — A request to fetch or purge persistent history.
