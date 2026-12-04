---
title: "CKRecordZone.ID"
path: /documentation/cloudkit/ckrecordzone/id
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/id
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordZone.ID

*Class*

An object that uniquely identifies a record zone in a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class ID
```

## Overview

Zones are a mechanism for grouping related records together. You create zone ID objects when you want to fetch an existing zone object or create a new zone with a specific name.

A record zone ID distinguishes one zone from another by a name string and the ID of the user who creates the zone. You should specify ASCII strings that don’t exceed 255 characters. When creating your own record zone ID objects, you can use names that have more meaning to your app or to the user, providing each zone name is unique within the specified database. You should set the owner name to the current user name or the name of another user. Get the current user name from [`CKCurrentUserDefaultName`](../ckcurrentuserdefaultname.md) or by calling [`fetchUserRecordID(completionHandler:)`](../ckcontainer/fetchuserrecordid(completionhandler_)~3a94ed.md).

When creating new record zones, make the name string in the record zone ID unique in the target database. Public databases don’t support custom zones, and only the user who owns the database can create zones in private databases.

Don’t create subclasses of this class.

### Interacting with Record Zone IDs

After you create a record zone ID, interactions with it typically include:

- Creating a [`CKRecord.ID`](../ckrecord/id.md) object so that you can fetch or create records in that zone.
- Retrieving an existing [`CKRecordZone`](../ckrecordzone.md) object from the database.

You don’t need to create a record zone ID to create a record zone. The [`CKRecordZone`](../ckrecordzone.md) class has initialization methods that create a record zone ID using the name string you provide.

#### Creating Record Zone IDs for Records

To create a new record in a custom zone, create a record zone ID that specifies the zone name. Use the record zone ID to create a [`CKRecord.ID`](../ckrecord/id.md), and then use the record ID to create the record.

#### Fetching a Record Zone Object from the Database

To fetch a record zone from the database, use a [`CKFetchRecordZonesOperation`](../ckfetchrecordzonesoperation.md) object or the [`fetch(withRecordZoneID:completionHandler:)`](../ckdatabase/fetch(withrecordzoneid_completionhandler_)~b821e8.md) method of [`CKDatabase`](../ckdatabase.md). Both techniques accept a record zone ID that you provide and retrieve the corresponding record zone object asynchronously. If you use the operation object, you can retrieve multiple record zones at the same time.

## Topics

### Creating a Record Zone ID

- [`init(zoneName:ownerName:)`](id/init(zonename_ownername_)-22irr~afc757.md) — Creates a record zone ID with the specified name and owner.

### Getting the Record Zone ID Attributes

- [`zoneName`](id/zonename.md) — The unique name of the record zone.
- [`ownerName`](id/ownername.md) — The ID of the user who owns the record zone.

### Accessing the Default Zone

- [`default`](id/default.md) — The default zone ID.
- [`defaultZoneName`](id/defaultzonename.md) — The name of the default zone.

### Initializers

- [`init(coder:)`](id/init(coder_)~4dd5ba.md)
- [`init(zoneName:ownerName:)`](id/init(zonename_ownername_)-2hzo4~ca1eab.md) *(deprecated)*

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

### Creating a Record Zone

- [`init(zoneName:)`](init(zonename_)~8de7c5.md) — Creates a record zone object with the specified zone name.
- [`init(zoneID:)`](init(zoneid_)~bca5cd.md) — Creates a record zone object with the specified zone ID.
