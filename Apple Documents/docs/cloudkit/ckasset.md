---
title: "CKAsset"
path: /documentation/cloudkit/ckasset
url: https://developer.apple.com/documentation/cloudkit/ckasset
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKAsset

*Class*

An external file that belongs to a record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKAsset
```

## Mentioned in

- [Encrypting User Data](encrypting-user-data.md)

## Overview

Use assets to incorporate external files into your app’s records, such as photos, videos, and binary files. Alternatively, use assets when a field’s value is more than a few kilobytes in size. To associate an instance of [`CKAsset`](ckasset.md) with a record, assign it to one of its fields.

> **Note**
>
> CloudKit stores only an asset’s data. If you require its filename, or any other file-system metadata, use one or more separate fields on the record to store it.

CloudKit stores an asset’s data separately from a record that references it, but maintains an association with that record. When you save a record that has an asset, CloudKit saves both the record and the asset to the server. Similarly, when you fetch the record, the server returns the record and the asset.

When you fetch a record that contains an asset, CloudKit stores the asset’s data in a staging area accessible to your app. Use the asset’s [`fileURL`](ckasset/fileurl.md) property to access its staged location. The system regularly deletes files in the staging area to reclaim disk space. To avoid this behavior, move the data into your app’s container as soon as you fetch it.

If you don’t require the asset when retrieving records, use the operation’s `desiredKeys` property to exclude the field. For more information, see [`CKFetchRecordsOperation`](ckfetchrecordsoperation.md), [`CKQueryOperation`](ckqueryoperation.md), and [`CKFetchRecordZoneChangesOperation`](ckfetchrecordzonechangesoperation.md).

If you no longer require an asset that’s on the server, you don’t delete it. Instead, orphan the asset by setting any fields that contain the asset to `nil` and then saving the record. CloudKit periodically deletes orphaned assets from the server.

## Topics

### Creating an Asset

- [`init(fileURL:)`](ckasset/init(fileurl_)~d18835.md) — Creates an asset that references a file.

### Getting the URL of the Asset

- [`fileURL`](ckasset/fileurl.md) — The URL for accessing the asset.

### Structures

- [`CKAsset.ExportedAssetID`](ckasset/exportedassetid.md) — An identifier that can be used for creating a server-side copy of a [`CKAsset`](ckasset.md) that already exists in iCloud, potentially in a different container.

### Initializers

- [`init(importing:)`](ckasset/init(importing_)~22b195.md) — Initialize a new [`CKAsset`](ckasset.md) that can be used to create a copy of an asset that already exists in iCloud, potentially in a different container.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CKRecordValueProtocol`](ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Schemas

- [Designing and Creating a CloudKit Database](designing-and-creating-a-cloudkit-database.md) — Create a schema to store your app’s objects as records in iCloud using CloudKit.
- [Managing iCloud Containers with CloudKit Database App](managing-icloud-containers-with-cloudkit-database-app.md) — Inspect and modify the schema and data for your app’s iCloud container.
- [`CKRecordZone`](ckrecordzone.md) — A database partition that contains related records.
- [`CKRecord`](ckrecord.md) — A collection of key-value pairs that store your app’s data.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.
- [Integrating a Text-Based Schema into Your Workflow](integrating-a-text-based-schema-into-your-workflow.md) — Define and update your schema with the CloudKit Schema Language.
