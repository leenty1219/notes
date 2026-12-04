---
title: "NSBatchUpdateResult"
path: /documentation/coredata/nsbatchupdateresult
url: https://developer.apple.com/documentation/coredata/nsbatchupdateresult
kind: class
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSBatchUpdateResult

*Class*

The result returned when executing a batch update request.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSBatchUpdateResult
```

## Topics

### Accessing Results

- [`result`](nsbatchupdateresult/result.md) — The result of a batch-update request, either the number of updated objects, the identifiers of the updated objects, or a status value.
- [`resultType`](nsbatchupdateresult/resulttype.md) — The type of result that Core Data returns from the request.
- [`NSBatchUpdateRequestResultType`](nsbatchupdaterequestresulttype.md) — Result types for a batch-update request.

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

### Data Updates

- [`NSBatchUpdateRequest`](nsbatchupdaterequest.md) — A request to Core Data to do a batch update of data in a persistent store without loading any data into memory.
