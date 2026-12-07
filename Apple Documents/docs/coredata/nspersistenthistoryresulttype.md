---
title: "NSPersistentHistoryResultType"
path: /documentation/coredata/nspersistenthistoryresulttype
url: https://developer.apple.com/documentation/coredata/nspersistenthistoryresulttype
kind: enum
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSPersistentHistoryResultType

*Enumeration*

The types of results from a persistent history change request.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum NSPersistentHistoryResultType
```

## Topics

### Result Types

- [`NSPersistentHistoryResultType.statusOnly`](nspersistenthistoryresulttype/statusonly.md) — The status of the persistent history change request.
- [`NSPersistentHistoryResultType.count`](nspersistenthistoryresulttype/count.md) — The number of persistent history changes since the requested date, token, or transaction.
- [`NSPersistentHistoryResultType.objectIDs`](nspersistenthistoryresulttype/objectids.md) — The identifiers of managed objects changed since the requested date, token, or transaction.
- [`NSPersistentHistoryResultType.transactionsAndChanges`](nspersistenthistoryresulttype/transactionsandchanges.md) — The persistent history transactions and changes since the requested date, token, or transaction.
- [`NSPersistentHistoryResultType.transactionsOnly`](nspersistenthistoryresulttype/transactionsonly.md) — The persistent history transactions since the requested date, token, or transaction.
- [`NSPersistentHistoryResultType.changesOnly`](nspersistenthistoryresulttype/changesonly.md) — The persistent history changes since the requested date, token, or transaction.

### Initializers

- [`init(rawValue:)`](nspersistenthistoryresulttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting History Results

- [`result`](nspersistenthistoryresult/result.md) — The result of the history request determined by the persistent history result type.
- [`resultType`](nspersistenthistoryresult/resulttype.md) — The type of result that the persistent history change request returns.
