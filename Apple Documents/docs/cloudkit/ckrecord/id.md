---
title: "CKRecord.ID"
path: /documentation/cloudkit/ckrecord/id
url: https://developer.apple.com/documentation/cloudkit/ckrecord/id
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecord.ID

*Class*

An object that uniquely identifies a record in a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class ID
```

## Overview

A record ID object consists of a name string and a zone ID. The name string is an ASCII string that doesn’t exceed 255 characters in length. When you create a record without specifying a record ID, the ID name string derives from a UUID and is, therefore, unique. When creating your own record ID objects, you can use names that have more meaning to your app or to the user, as long as each name is unique within the specified zone. For example, you might use a document name for the name string.

CloudKit uniques records by recordID within a specified database, but you can reuse record IDs in different databases. Each container has a public and a private database, and the private database is different for each unique user. This configuration provides for the reusing of record IDs in each user’s private database, but ensures that only one record uses a specific record ID in the public database.

CloudKit generally creates record IDs when it first saves a new record, but you might manually instantiate instances of `CKRecordID` in  specific situations. For example, you must create an instance when saving a record in a zone other than the default zone. You also instantiate instances of `CKRecordID` when retrieving specific records from a database.

Don’t subclass `CKRecordID`.

### Interacting with Record IDs

After you create a `CKRecordID` object, interactions with that object typically involve creating a new record or retrieving an existing record from a database.

You might also use record IDs when you can’t use a [`CKRecord.Reference`](reference.md) object to refer to a record. References are only valid within a single zone of a database. To refer to objects outside of the current zone or database, save the strings in the record’s `CKRecordID` and [`CKRecordZone.ID`](../ckrecordzone/id.md) objects. When you want to retrieve the record later, use those strings to recreate the record and zone ID objects so that you can fetch the record.

#### Creating Record IDs for New Records

To assign a custom record ID to a new record, you must create the `CKRecordID` object first. You need to know the intended name and zone information for that record, which might also require creating a [`CKRecordZone.ID`](../ckrecordzone/id.md) object. After creating the record ID object, initialize your new record using its [`init(recordType:recordID:)`](init(recordtype_recordid_)~1c9aad.md) method.

#### Using Record IDs to Fetch Records

Use a record ID to fetch the corresponding [`CKRecord`](../ckrecord.md) object from a database quickly. You perform the fetch operation using a [`CKFetchRecordsOperation`](../ckfetchrecordsoperation.md) object or the [`fetch(withRecordID:completionHandler:)`](../ckdatabase/fetch(withrecordid_completionhandler_)~32e038.md) method of the [`CKDatabase`](../ckdatabase.md) class. In both cases, CloudKit returns the record asynchronously using the handler you provide.

## Topics

### Creating a Record ID

- [`init(recordName:)`](id/init(recordname_)~7c4c2e.md) — Creates a new record ID with the specified name in the default zone.
- [`init(recordName:zoneID:)`](id/init(recordname_zoneid_)~fab7f2.md) — Creates a new record ID with the specified name and zone information.
- [`CKRecordNameZoneWideShare`](../ckrecordnamezonewideshare.md) — The name of a share record that manages a shared record zone.

### Getting the Record ID’s Name

- [`recordName`](id/recordname.md) — The unique name of the record.

### Getting the Record ID’s Zone

- [`zoneID`](id/zoneid.md) — The ID of the zone that contains the record.

### Initializers

- [`init(coder:)`](id/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing the Record’s Metadata

- [`recordID`](recordid.md) — The unique ID of the record.
- [`recordType`](recordtype-6v7au.md) — The value that your app defines to identify the type of record.
- [`CKRecord.SystemType`](systemtype.md) — Possible values for record types of system records.
- [`creationDate`](creationdate.md) — The time when CloudKit first saves the record to the server.
- [`creatorUserRecordID`](creatoruserrecordid.md) — The ID of the user who creates the record.
- [`modificationDate`](modificationdate.md) — The most recent time that CloudKit saved the record to the server.
- [`lastModifiedUserRecordID`](lastmodifieduserrecordid.md) — The ID of the user who most recently modified the record.
- [`recordChangeTag`](recordchangetag.md) — The server change token for the record.
