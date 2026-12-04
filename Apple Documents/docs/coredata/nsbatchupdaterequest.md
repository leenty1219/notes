---
title: "NSBatchUpdateRequest"
path: /documentation/coredata/nsbatchupdaterequest
url: https://developer.apple.com/documentation/coredata/nsbatchupdaterequest
kind: class
module: Core Data
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSBatchUpdateRequest

*Class*

A request to Core Data to do a batch update of data in a persistent store without loading any data into memory.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
class NSBatchUpdateRequest
```

## Topics

### Creating a Request

- [`init(entity:)`](nsbatchupdaterequest/init(entity_)~0245d8.md) — Creates a batch-update request for a managed entity.
- [`init(entityName:)`](nsbatchupdaterequest/init(entityname_)~32a55b.md) — Creates a batch-update request for a named managed entity.

### Configuring a Request

- [`entity`](nsbatchupdaterequest/entity.md) — The managed entity to update data for.
- [`entityName`](nsbatchupdaterequest/entityname.md) — The name of the managed entity to update data for.
- [`includesSubentities`](nsbatchupdaterequest/includessubentities.md) — A Boolean value that indicates whether to update subentities.
- [`predicate`](nsbatchupdaterequest/predicate.md) — A predicate that identifies the objects to update.
- [`propertiesToUpdate`](nsbatchupdaterequest/propertiestoupdate.md) — A dictionary of property description pairs that describe the updates.
- [`resultType`](nsbatchupdaterequest/resulttype.md) — The type of result that Core Data returns from the request.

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

### Data Updates

- [`NSBatchUpdateResult`](nsbatchupdateresult.md) — The result returned when executing a batch update request.
