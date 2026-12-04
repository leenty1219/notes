---
title: "NSPersistentStoreRequestType"
path: /documentation/coredata/nspersistentstorerequesttype
url: https://developer.apple.com/documentation/coredata/nspersistentstorerequesttype
kind: enum
module: Core Data
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# NSPersistentStoreRequestType

*Enumeration*

Constants that specify the types of fetch requests.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum NSPersistentStoreRequestType
```

## Overview

[`requestType`](nspersistentstorerequest/requesttype.md) uses these constants.

## Topics

### Constants

- [`NSPersistentStoreRequestType.fetchRequestType`](nspersistentstorerequesttype/fetchrequesttype.md) — Specifies that the request returns managed objects.
- [`NSPersistentStoreRequestType.saveRequestType`](nspersistentstorerequesttype/saverequesttype.md) — Specifies that the request saves managed objects.
- [`NSPersistentStoreRequestType.batchInsertRequestType`](nspersistentstorerequesttype/batchinsertrequesttype.md) — A request that inserts data into a persistent store using a batch of managed objects or dictionaries.
- [`NSPersistentStoreRequestType.batchUpdateRequestType`](nspersistentstorerequesttype/batchupdaterequesttype.md) — A request that updates data for multiple managed objects in a persistent store.
- [`NSPersistentStoreRequestType.batchDeleteRequestType`](nspersistentstorerequesttype/batchdeleterequesttype.md) — A request that deletes data for multiple managed objects from a persistent store.

### Initializers

- [`init(rawValue:)`](nspersistentstorerequesttype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring a Request

- [`affectedStores`](nspersistentstorerequest/affectedstores.md) — The stores the request should be sent to.
- [`requestType`](nspersistentstorerequest/requesttype.md) — The type of the fetch request.
