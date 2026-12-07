---
title: "CKFetchRecordZonesOperation"
path: /documentation/cloudkit/ckfetchrecordzonesoperation
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordzonesoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKFetchRecordZonesOperation

*Class*

An operation for retrieving record zones from a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKFetchRecordZonesOperation
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)

## Overview

Use this operation object to fetch record zones so that you can ascertain their capabilities.

If you assign a handler to the [`completionBlock`](../foundation/operation/completionblock.md) property of the operation, CloudKit calls it after the operation executes and returns its results. You can use the handler to perform any housekeeping tasks that relate to the operation, but don’t use it to process the results of the operation. The handler you specify should manage any failures, whether due to an error or an explicit cancellation.

## Topics

### Initializing the Zone Fetch Operation

- [`init(recordZoneIDs:)`](ckfetchrecordzonesoperation/init(recordzoneids_)~b2729a.md) — Creates an operation for fetching the specified record zones.
- [`init()`](ckfetchrecordzonesoperation/init().md) — Creates an empty fetch zones operation.

### Getting All Record Zones

- [`fetchAllRecordZonesOperation()`](ckfetchrecordzonesoperation/fetchallrecordzonesoperation().md) — Returns an operation for fetching all record zones in the current database.

### Configuring a Zone Fetch Operation

- [`recordZoneIDs`](ckfetchrecordzonesoperation/recordzoneids.md) — The IDs of the record zones to retrieve.

### Processing Zone Fetch Results

- [`fetchRecordZonesCompletionBlock`](ckfetchrecordzonesoperation/fetchrecordzonescompletionblock.md) — The closure to execute after CloudKit retrieves all of the record zones. *(deprecated)*

### Instance Properties

- [`fetchRecordZonesResultBlock`](ckfetchrecordzonesoperation/fetchrecordzonesresultblock.md) — The closure to execute after CloudKit retrieves all of the record zones.
- [`perRecordZoneResultBlock`](ckfetchrecordzonesoperation/perrecordzoneresultblock.md) — The closure to execute when a record zone becomes available.

## Relationships

### Inherits From

- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Fetch Requests

- [`CKFetchRecordsOperation`](ckfetchrecordsoperation.md) — An operation for retrieving records from a database.
