---
title: "NSBatchInsertResult"
path: /documentation/coredata/nsbatchinsertresult
url: https://developer.apple.com/documentation/coredata/nsbatchinsertresult
kind: class
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSBatchInsertResult

*Class*

The result that Core Data returns when executing a batch-insertion request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class NSBatchInsertResult
```

## Topics

### Accessing Results

- [`result`](nsbatchinsertresult/result.md) — The result of a batch-insertion request.
- [`resultType`](nsbatchinsertresult/resulttype.md) — The type of result that Core Data returns from this request.
- [`NSBatchInsertRequestResultType`](nsbatchinsertrequestresulttype.md) — Result types for a batch-insertion request.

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

### Data Inserts

- [`NSBatchInsertRequest`](nsbatchinsertrequest.md) — A request to insert a batch of data in a persistent store.
