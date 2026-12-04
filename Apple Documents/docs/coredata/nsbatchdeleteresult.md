---
title: "NSBatchDeleteResult"
path: /documentation/coredata/nsbatchdeleteresult
url: https://developer.apple.com/documentation/coredata/nsbatchdeleteresult
kind: class
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSBatchDeleteResult

*Class*

An object that describes the result of a batch delete request.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSBatchDeleteResult
```

## Topics

### Accessing the Result

- [`result`](nsbatchdeleteresult/result.md) — The value the request returns after it executes.
- [`resultType`](nsbatchdeleteresult/resulttype.md) — The data type of the request’s result value.
- [`NSBatchDeleteRequestResultType`](nsbatchdeleterequestresulttype.md) — The types of result a batch delete request can provide when it executes.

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

### Data Deletion

- [`NSBatchDeleteRequest`](nsbatchdeleterequest.md) — A request that deletes objects in the SQLite persistent store without loading them into memory.
