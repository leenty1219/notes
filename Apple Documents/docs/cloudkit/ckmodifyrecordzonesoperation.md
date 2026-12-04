---
title: "CKModifyRecordZonesOperation"
path: /documentation/cloudkit/ckmodifyrecordzonesoperation
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordzonesoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKModifyRecordZonesOperation

*Class*

An operation that modifies one or more record zones.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKModifyRecordZonesOperation
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)
- [Responding to Requests to Delete Data](responding-to-requests-to-delete-data.md)

## Overview

After you create one or more record zones, use this operation to save those zones to the database. You can also use the operation to delete record zones and their records.

If you assign a handler to the [`completionBlock`](../foundation/operation/completionblock.md) property of the operation, CloudKit calls the handler after the operation executes and returns its results. Use the handler to perform housekeeping tasks for the operation, but don’t use it to process the results of the operation. The handler you provide should manage any failures of the operation, whether due to an error or an explicit cancellation.

## Topics

### Creating a Modify Zones Operation

- [`init(recordZonesToSave:recordZoneIDsToDelete:)`](ckmodifyrecordzonesoperation/init(recordzonestosave_recordzoneidstodelete_)~c3a743.md) — Creates an operation for modifying the specified record zones.
- [`init()`](ckmodifyrecordzonesoperation/init().md) — Creates an empty modify record zones operation.

### Configuring the Modify Zones Operation

- [`recordZonesToSave`](ckmodifyrecordzonesoperation/recordzonestosave.md) — The record zones to save to the database.
- [`recordZoneIDsToDelete`](ckmodifyrecordzonesoperation/recordzoneidstodelete.md) — The IDs of the record zones to delete permanently from the database.

### Processing the Modify Zones Results

- [`modifyRecordZonesCompletionBlock`](ckmodifyrecordzonesoperation/modifyrecordzonescompletionblock.md) — The closure to execute after CloudKit modifies all of the record zones. *(deprecated)*

### Instance Properties

- [`modifyRecordZonesResultBlock`](ckmodifyrecordzonesoperation/modifyrecordzonesresultblock.md) — The closure to execute after CloudKit modifies all of the record zones.
- [`perRecordZoneDeleteBlock`](ckmodifyrecordzonesoperation/perrecordzonedeleteblock-6c82y.md) — The closure to execute when CloudKit deletes a record zone.
- [`perRecordZoneSaveBlock`](ckmodifyrecordzonesoperation/perrecordzonesaveblock-1m45y.md) — The closure to execute when CloudKit saves a record zone.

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

### Transactions

- [`CKModifyRecordsOperation`](ckmodifyrecordsoperation.md) — An operation that modifies one or more records.
