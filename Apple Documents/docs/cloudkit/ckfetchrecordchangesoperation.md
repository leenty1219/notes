---
title: "CKFetchRecordChangesOperation"
path: /documentation/cloudkit/ckfetchrecordchangesoperation
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordchangesoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)"
---

# CKFetchRecordChangesOperation

*Class*

An operation that reports on the changed and deleted records in the specified record zone.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 3.0)

```swift
class CKFetchRecordChangesOperation
```

## Overview

Use this type of operation object to optimize fetch operations for sets of records you manage locally. Specifically, use it when you maintain a local cache of your record data and need to synchronize that cache periodically with the server.

To get the most benefit out of a `CKFetchRecordChangesOperation` object, you must maintain a local cache of the records from the specified zone. Each time you fetch changes from that zone, the server provides a token that identifies your request. With each subsequent fetch request, you initialize the operation object with the token from the previous request, and the server returns only the records with changes since that request.

The blocks you assign to process the fetched records execute serially on an internal queue that the operation manages. You must provide blocks capable of executing on a background thread, so any tasks that require access to the main thread must redirect accordingly.

If you assign a completion block to the [`completionBlock`](../foundation/operation/completionblock.md) property of the operation object, the system calls the completion block after the operation executes and returns its results to you. You can use a completion block to perform housekeeping tasks for the operation, but don’t use it to process the results of the operation. Any completion block you specify should handle the failure of the operation to complete its task, whether due to an error or an explicit cancellation.

## Topics

### Creating the Fetch Record Changes Operation

- [`init(recordZoneID:previousServerChangeToken:)`](ckfetchrecordchangesoperation/init(recordzoneid_previousserverchangetoken_)~c4addd.md) — Creates an operation for fetching changes in the specified record zone. *(deprecated)*
- [`init()`](ckfetchrecordchangesoperation/init().md) — Creates an empty fetch record changes operation. *(deprecated)*

### Configuring the Fetch Record Changes Operation

- [`recordZoneID`](ckfetchrecordchangesoperation/recordzoneid.md) — The ID of the record zone with the records you want to fetch. *(deprecated)*
- [`previousServerChangeToken`](ckfetchrecordchangesoperation/previousserverchangetoken.md) — The token that identifies the starting point for retrieving changes. *(deprecated)*
- [`desiredKeys`](ckfetchrecordchangesoperation/desiredkeys.md) — The fields to fetch for the requested records. *(deprecated)*
- [`resultsLimit`](ckfetchrecordchangesoperation/resultslimit.md) — The maximum number of changed records to report with this operation object. *(deprecated)*
- [`moreComing`](ckfetchrecordchangesoperation/morecoming.md) — A Boolean value that indicates whether more results are available. *(deprecated)*

### Processing the Fetch Record Changes Results

- [`recordChangedBlock`](ckfetchrecordchangesoperation/recordchangedblock.md) — The block to execute with the contents of a changed record. *(deprecated)*
- [`recordWithIDWasDeletedBlock`](ckfetchrecordchangesoperation/recordwithidwasdeletedblock.md) — The block to execute with the ID of a deleted record. *(deprecated)*
- [`fetchRecordChangesCompletionBlock`](ckfetchrecordchangesoperation/fetchrecordchangescompletionblock.md) — The block to execute when the system finishes processing all changes. *(deprecated)*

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

### Deprecated classes

- [`CKDiscoverAllUserIdentitiesOperation`](ckdiscoveralluseridentitiesoperation.md) — An operation that uses the device’s contacts to search for discoverable iCloud users. *(deprecated)*
- [`CKDiscoverUserIdentitiesOperation`](ckdiscoveruseridentitiesoperation.md) — An operation that uses the provided criteria to search for discoverable iCloud users. *(deprecated)*
