---
title: "CKRecordZone"
path: /documentation/cloudkit/ckrecordzone
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordZone

*Class*

A database partition that contains related records.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKRecordZone
```

## Overview

Zones are an important part of how you organize your data. The public and private databases each have a single default zone. In the private database, you can use [`CKRecordZone`](ckrecordzone.md) objects to create additional custom zones as necessary. Use custom zones to arrange and encapsulate groups of related records in the private database. Custom zones support other capabilities too, such as the ability to write multiple records as a single atomic transaction.

Treat each custom zone as a single unit of data that is separate from every other zone in the database. You can add records inside the zone. You can also create links between the records inside a zone by using the [`CKRecord.Reference`](ckrecord/reference.md) class. However, the [`CKRecord.Reference`](ckrecord/reference.md) class doesn’t support cross-zone linking, so each reference object must point to a record in the same zone as the current record.

Use the [`CKRecordZone`](ckrecordzone.md) class as-is and don’t subclass it.

### Creating a Custom Record Zone

Generally, you use instances of this class to create and manage custom zones. Although you can use this class to retrieve a database’s default zone, most operations act on records in the default zone by default, so you rarely need to specify it explicitly.

To create a custom zone, use [`CKRecordZone`](ckrecordzone.md) to create the zone object, and then save that zone to the user’s private database using a [`CKModifyRecordZonesOperation`](ckmodifyrecordzonesoperation.md) object. You can’t save any records in the zone until you save it to the database. When creating records, explicitly specify the zone ID if you want the records to reside in a specific zone; otherwise, they save to the default zone. You can’t create custom zones in a public database.

After creating a `CKRecordZone` object and saving it to the database, you don’t interact with the object much. Instead, most interactions occur with its corresponding [`CKRecordZone.ID`](ckrecordzone/id.md) object, which you use to refer to the zone when creating records.

## Topics

### Creating a Record Zone

- [`init(zoneName:)`](ckrecordzone/init(zonename_)~8de7c5.md) — Creates a record zone object with the specified zone name.
- [`init(zoneID:)`](ckrecordzone/init(zoneid_)~bca5cd.md) — Creates a record zone object with the specified zone ID.
- [`CKRecordZone.ID`](ckrecordzone/id.md) — An object that uniquely identifies a record zone in a database.

### Getting the Default Record Zone

- [`default()`](ckrecordzone/default().md) — Returns the default record zone.

### Getting the Zone Attributes

- [`zoneID`](ckrecordzone/zoneid.md) — The unique ID of the zone.
- [`capabilities`](ckrecordzone/capabilities-swift.property.md) — The capabilities that the zone supports.
- [`CKRecordZone.Capabilities`](ckrecordzone/capabilities-swift.struct.md) — The capabilities that a record zone supports.

### Sharing Records

- [`share`](ckrecordzone/share.md) — A reference to the record zone’s share record.

### Initializers

- [`init(coder:)`](ckrecordzone/init(coder_)~4dd5ba.md)

### Instance Properties

- [`encryptionScope`](ckrecordzone/encryptionscope-swift.property.md) — The encryption scope determines the granularity at which CloudKit stores encryption keys within the zone.

### Enumerations

- [`CKRecordZone.EncryptionScope`](ckrecordzone/encryptionscope-swift.enum.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Schemas

- [Designing and Creating a CloudKit Database](designing-and-creating-a-cloudkit-database.md) — Create a schema to store your app’s objects as records in iCloud using CloudKit.
- [Managing iCloud Containers with CloudKit Database App](managing-icloud-containers-with-cloudkit-database-app.md) — Inspect and modify the schema and data for your app’s iCloud container.
- [`CKRecord`](ckrecord.md) — A collection of key-value pairs that store your app’s data.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.
- [`CKAsset`](ckasset.md) — An external file that belongs to a record.
- [Integrating a Text-Based Schema into Your Workflow](integrating-a-text-based-schema-into-your-workflow.md) — Define and update your schema with the CloudKit Schema Language.
