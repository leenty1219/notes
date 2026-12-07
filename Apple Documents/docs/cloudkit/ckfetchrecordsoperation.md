---
title: "CKFetchRecordsOperation"
path: /documentation/cloudkit/ckfetchrecordsoperation
url: https://developer.apple.com/documentation/cloudkit/ckfetchrecordsoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKFetchRecordsOperation

*Class*

An operation for retrieving records from a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKFetchRecordsOperation
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)

## Overview

Use this operation to retrieve the entire contents of each record or only a subset of its contained values. As records become available, the operation object reports progress about the state of the operation to several different blocks, which you can use to process the results.

Fetching records is a common use of CloudKit, even if your app doesn’t cache record IDs locally. For example, when you fetch a record related to the current record through a [`CKRecord.Reference`](ckrecord/reference.md) object, you use the ID in the reference to perform the fetch.

The handlers you assign to process the fetched records execute serially on an internal queue that the fetch operation manages. You must provide handlers capable of executing on a background thread, so any tasks that require access to the main thread must redirect accordingly.

In addition to data records, a fetch records operation can fetch the current user record. The [`fetchCurrentUserRecordOperation()`](ckfetchrecordsoperation/fetchcurrentuserrecordoperation().md) method returns a specially configured operation object that retrieves the current user record. That record is a standard [`CKRecord`](ckrecord.md) object that has no content initially. You can add data to the user record and save it as necessary. Don’t store sensitive personal information, such as passwords, in the user record because other users of your app can access the discoverable user record in a public database. If you must store sensitive information about a user, do so in a separate record that is accessible only to that user.

If you assign a closure to the [`completionBlock`](../foundation/operation/completionblock.md) property of the operation object, CloudKit calls it after the operation executes and returns its results. Use a closure to perform any housekeeping tasks for the operation, but don’t use it to process the results of the operation. The closure you specify should handle the failure of the operation to complete its task, whether due to an error or an explicit cancellation.

## Topics

### Creating a Record Fetch Operation

- [`init(recordIDs:)`](ckfetchrecordsoperation/init(recordids_)~515e6c.md) — Creates a fetch operation for retrieving the records with the specified IDs.
- [`init()`](ckfetchrecordsoperation/init().md) — Creates an empty fetch operation.

### Getting the Current User Record

- [`fetchCurrentUserRecordOperation()`](ckfetchrecordsoperation/fetchcurrentuserrecordoperation().md) — Returns a fetch operation for retrieving the current user record.

### Configuring a Record Fetch Operation

- [`recordIDs`](ckfetchrecordsoperation/recordids.md) — The record IDs of the records to fetch.
- [`desiredKeys`](ckfetchrecordsoperation/desiredkeys-31bbq.md) — The fields of the records to fetch.

### Processing Record Fetch Results

- [`perRecordProgressBlock`](ckfetchrecordsoperation/perrecordprogressblock.md) — The closure to execute with progress information for individual records.
- [`perRecordCompletionBlock`](ckfetchrecordsoperation/perrecordcompletionblock.md) — The closure to execute when a record becomes available. *(deprecated)*
- [`fetchRecordsCompletionBlock`](ckfetchrecordsoperation/fetchrecordscompletionblock.md) — The closure to execute after CloudKit retrieves all of the records. *(deprecated)*

### Instance Properties

- [`fetchRecordsResultBlock`](ckfetchrecordsoperation/fetchrecordsresultblock.md) — The closure to execute after CloudKit retrieves all of the records.
- [`perRecordResultBlock`](ckfetchrecordsoperation/perrecordresultblock.md) — The closure to execute when a record becomes available.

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

- [`CKFetchRecordZonesOperation`](ckfetchrecordzonesoperation.md) — An operation for retrieving record zones from a database.
