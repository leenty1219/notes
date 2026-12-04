---
title: "CKRecord"
path: /documentation/cloudkit/ckrecord
url: https://developer.apple.com/documentation/cloudkit/ckrecord
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecord

*Class*

A collection of key-value pairs that store your app’s data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKRecord
```

## Mentioned in

- [Designing and Creating a CloudKit Database](designing-and-creating-a-cloudkit-database.md)
- [Encrypting User Data](encrypting-user-data.md)

## Overview

Records are the fundamental objects that manage data in CloudKit. You can define any number of record types for your app, with each record type corresponding to a different type of information. Within a record type, you then define one or more fields, each with a name and a value. Records can contain simple data types, such as strings and numbers, or more complex types, such as geographic locations or pointers to other records.

An important step in using CloudKit is defining the record types your app supports. A new record object doesn’t contain any keys or values. During development, you can add new keys and values at any time. The first time you set a value for a key and save the record, the server associates that type with the key for all records of the same type. The `CKRecord` class doesn’t impose these type constraints or do any local validation of a record’s contents. CloudKit enforces these constraints when you save the records.

> **Note**
>
> The ability to add new keys is only possible during development. When you deploy to a production environment, the server returns an error if you try to specify an unknown record type or try to save a record that contains unknown keys.

Although records behave like dictionaries, there are limitations to the types of values you can assign to keys. The following are the object types that the `CKRecord` class supports. Attempting to specify objects of any other type results in failure. Fields of all types are searchable unless otherwise noted.

### Supported Data Types

`CKRecord` fields support the following data types:

- **[`NSString`](../foundation/nsstring.md)**: Stores relatively small amounts of text. Although strings themselves can be any length, use a [`CKAsset`](ckasset.md) to store large amounts of text.
- **[`NSNumber`](../foundation/nsnumber.md)**: Stores any numerical information, including integers and floating-point numbers.
- **[`NSData`](../foundation/nsdata.md)**: Stores arbitrary bytes of data. A typical use for data objects is to map the bytes that they contain to a `struct`. Don’t use data objects for storing large binary data files; use a [`CKAsset`](ckasset.md) instead. Data fields aren’t searchable.
- **[`NSDate`](../foundation/nsdate.md)**: Stores day and time information in an accessible form.
- **[`NSArray`](../foundation/nsarray.md)**: Stores one or more objects of any other type in this table. You can store arrays of strings, arrays of numbers, arrays of references, and so on.
- **[`CLLocation`](../corelocation/cllocation.md)**: Stores geographic coordinate data. You use locations in conjunction with the Core Location framework and any other services that handle location information.
- **[`CKAsset`](ckasset.md)**: Associates a disk-based file with the record. Although assets have a close association with records, you manage them separately. For more information about using assets, see [`CKAsset`](ckasset.md).
- **[`CKRecord.Reference`](ckrecord/reference.md)**: Creates a link to a related record. A reference stores the ID of the target record. The advantage of using a reference instead of storing the ID as a string is that references can initiate cascade deletions of dependent records. The disadvantage is that references can only link between records in the same record zone. For more information, see [`CKRecord.Reference`](ckrecord/reference.md).

> **Important**
>
> To ensure the speed of fetching and saving records, the data that a record stores must not exceed 1 MB. Assets don’t count toward this limit, but all other data types do.

### Defining Records

The process for defining your record types depends entirely on your app and the data you’re trying to represent. It’s best to design records that encapsulate data for one unit of information. For example, you might use one record type to store an employee’s name, job title, and date of hire, and use a separate record type to store the employee’s address information. Using different record types lets you manage, manipulate, and validate the two types of information separately.

Use fields that contain [`CKRecord.Reference`](ckrecord/reference.md) objects to establish relationships between different types of records. After you define your record types, use the iCloud Dashboard to set them up. During development, you can also create new record types programmatically.

### Indexing the Fields of a Record

Indexes make it possible to search the contents of your records efficiently. During development, the server indexes all fields with data types it can use in the predicate of a query. This automatic indexing makes it easier to experiment with queries during development, but the indexes require space in a database, and require time to generate and maintain.

To manage the indexing behavior of your records in the production environment, use CloudKit Dashboard. When migrating your schema from the development environment to the production environment, enable indexing only for the fields that your app uses in queries, and disable it for all other fields.

### Customizing Records

Use this class as-is to manage data coming from or going to the server, and don’t subclass it.

### Storing Records Locally

If you store records in a local database, use the [`encodeSystemFields(with:)`](ckrecord/encodesystemfields(with_)~4b3c9b.md) method to encode and store the record’s metadata. The metadata contains the record ID and the change tag, which you need later to sync records in a local database with those in CloudKit.

## Topics

### Creating a Record

- [`init(recordType:recordID:)`](ckrecord/init(recordtype_recordid_)~1c9aad.md) — Creates a record using an ID that you provide.
- [`CKRecord.RecordType`](ckrecord/recordtype-swift.typealias.md) — The data type that CloudKit requires for record types.
- [`CKRecord.FieldKey`](ckrecord/fieldkey.md) — The data type that CloudKit requires for record field names.
- [`init(recordType:zoneID:)`](ckrecord/init(recordtype_zoneid_)~88fa73.md) — Creates a record in the specified zone. *(deprecated)*

### Accessing the Record’s Fields

- [`object(forKey:)`](ckrecord/object(forkey_)~d522e8.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-51whk~56db8e.md) — Returns the object that the record stores for the specified key.
- [`subscript(_:)`](ckrecord/subscript(__)-4g91i~df6564.md) — Returns the object that the record stores for the specified key.
- [`setObject(_:forKey:)`](ckrecord/setobject(__forkey_)~4e79f7.md) — Stores an object in the record using the specified key.
- [`allKeys()`](ckrecord/allkeys().md) — Returns an array of the record’s keys.
- [`changedKeys()`](ckrecord/changedkeys().md) — Returns an array of keys with recent changes to their values.
- [`makeIterator()`](ckrecord/makeiterator().md) — Returns an iterator of the record’s key-value pairs.
- [`CKRecordKeyValueIterator`](ckrecordkeyvalueiterator.md) — An iterator of the record’s key-value pairs.
- [`CKRecordValueProtocol`](ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CKRecordValue`](ckrecordvalue-swift.typealias.md) — A data type for objects that CloudKit stores on the server.

### Accessing the Record’s Metadata

- [`recordID`](ckrecord/recordid.md) — The unique ID of the record.
- [`recordType`](ckrecord/recordtype-6v7au.md) — The value that your app defines to identify the type of record.
- [`CKRecord.SystemType`](ckrecord/systemtype.md) — Possible values for record types of system records.
- [`creationDate`](ckrecord/creationdate.md) — The time when CloudKit first saves the record to the server.
- [`creatorUserRecordID`](ckrecord/creatoruserrecordid.md) — The ID of the user who creates the record.
- [`modificationDate`](ckrecord/modificationdate.md) — The most recent time that CloudKit saved the record to the server.
- [`lastModifiedUserRecordID`](ckrecord/lastmodifieduserrecordid.md) — The ID of the user who most recently modified the record.
- [`recordChangeTag`](ckrecord/recordchangetag.md) — The server change token for the record.
- [`CKRecord.ID`](ckrecord/id.md) — An object that uniquely identifies a record in a database.

### Encrypting the Record’s Values

- [`encryptedValues`](ckrecord/encryptedvalues.md) — An object that manages the record’s encrypted key-value pairs.

### Getting Data for Full-Text Searches

- [`allTokens()`](ckrecord/alltokens().md) — Returns an array of strings to use for full-text searches of the field’s string-based values.

### Encoding the Record’s Metadata

- [`encodeSystemFields(with:)`](ckrecord/encodesystemfields(with_)~4b3c9b.md) — Encodes the record’s system fields using the specified archiver.

### Sharing Records

- [`parent`](ckrecord/parent.md) — A reference to the record’s parent record.
- [`share`](ckrecord/share.md) — A reference to the share object that determines the share status of the record.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.
- [`setParent(_:)`](ckrecord/setparent(__)-23du1~2f84cd.md) — Creates and sets a reference object for a parent from its record.
- [`setParent(_:)`](ckrecord/setparent(__)-7egcx~8f6ef7.md) — Creates and sets a reference object for a parent from the parent’s record ID.
- [`CKRecord.SystemFieldKey`](ckrecord/systemfieldkey.md) — Possible values for types of system field keys on records.

### Initializers

- [`init(coder:)`](ckrecord/init(coder_)~4dd5ba.md)

### Default Implementations

- [Sequence Implementations](ckrecord/sequence-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CKShare`](ckshare.md) — A specialized record type that manages a collection of shared records.

### Conforms To

- [`CKRecordKeyValueSetting`](ckrecordkeyvaluesetting.md) — A protocol for managing the key-value pairs of a CloudKit record.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Schemas

- [Designing and Creating a CloudKit Database](designing-and-creating-a-cloudkit-database.md) — Create a schema to store your app’s objects as records in iCloud using CloudKit.
- [Managing iCloud Containers with CloudKit Database App](managing-icloud-containers-with-cloudkit-database-app.md) — Inspect and modify the schema and data for your app’s iCloud container.
- [`CKRecordZone`](ckrecordzone.md) — A database partition that contains related records.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.
- [`CKAsset`](ckasset.md) — An external file that belongs to a record.
- [Integrating a Text-Based Schema into Your Workflow](integrating-a-text-based-schema-into-your-workflow.md) — Define and update your schema with the CloudKit Schema Language.
