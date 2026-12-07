---
title: "CKRecord.Reference"
path: /documentation/cloudkit/ckrecord/reference
url: https://developer.apple.com/documentation/cloudkit/ckrecord/reference
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecord.Reference

*Class*

A relationship between two records in a record zone.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class Reference
```

## Mentioned in

- [Designing and Creating a CloudKit Database](../designing-and-creating-a-cloudkit-database.md)
- [Encrypting User Data](../encrypting-user-data.md)

## Overview

A `CKReference` object creates a many-to-one relationship between records in your database. Each reference object stores information about the one record that is the target of the reference. You then save the reference object in the fields of one or more records to create a link from those records to the target. You may only create references between records within the same zone of the same database.

References create a stronger relationship between records than just saving the ID of a record as a string. Specifically, you can use references to create an ownership model between two records. When the reference object’s action is [`CKRecord.ReferenceAction.deleteSelf`](referenceaction/deleteself.md), the target of the reference—that is, the record in the reference’s [`recordID`](reference/recordid.md) property—becomes the owner of the source record. Deleting the target (owner) record deletes all its source records. The deletion of any owned records can trigger further deletions if those records are the owners of other records. If a record contains two or more `CKReference` objects with an action of [`CKRecord.ReferenceAction.deleteSelf`](referenceaction/deleteself.md), CloudKit deletes the record when it deletes any of the objects it references.

> **Note**
>
> It is permissible to create circular owning references for a set of records.

To save multiple records that contain references between them, save the target records first or save all the records in one batch operation using [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md).

### Interacting with Reference Objects

You use reference objects to create strong links between two records and to search for related fields. When you create new records, you create reference objects and assign them to fields of your records. The only other time you create reference objects is when you build a search predicate to search for related records.

#### Linking to Another Record

To link records together and create a strong relationship between them, create a new `CKReference` object, initialize it with the owner record, and assign that reference object to a field of the owned record. When you design the relationships among your own records, make the owner the more important of two related records. The owner record rarely depends on any records that point to it. The owner record is also the one that you typically fetch first from the database.

> **Important**
>
> There is a hard limit to the number of references with a [`CKRecord.ReferenceAction.deleteSelf`](referenceaction/deleteself.md) action that any one record can have. This limit is 750 references, and any attempt to exceed it results in an error from the server.

The figure below shows an example of a relationship between a to-do list record and a set of item records that represent individual items to complete. The to-do list is the primary record, or owner, in the relationship because it represents the entire to-do list, including all items on the list. As a result, each item record has a field that contains a `CKReference` object that points to the owning to-do list record.

![A figure that shows the relationship between a parent record and its children.](https://developer.apple.com/images/com.apple.cloudkit/media-1965777@2x.png)

The following code sample shows how to create the reference object for each item record and configure it to point at the list record:

**Swift**

```swift
itemRecord["owningList"] = CKReference(record: listRecord, action: .deleteSelf)
```

**Objective-C**

```objc
CKReference* ref = [[CKReference alloc] initWithRecord:listRecord action:CKReferenceActionDeleteSelf];
itemRecord[@"owningList"] = ref;
```

An ownership type of organization is useful even if one object doesn’t explicitly own another. Ownership helps establish the relationships between records and how you search for them in the database. Ownership doesn’t require the deletion of the owned records when you delete their owner record. You can prevent such deletions by specifying the [`CKRecord.ReferenceAction.none`](referenceaction/none.md) action when you create a `CKReference` object.

> **Note**
>
> When you’re creating a `CKReference` between two objects and you have both objects in memory, be sure to fetch the object on the receiving end of the relationship. This is due to the creation of the `CKReference` between the two objects altering the [`recordChangeTag`](recordchangetag.md) of the receiving object on the server.

#### Searching for Related Records

When you want to find records for a single owner object, you create a `CKReference` object and use it to build your search predicate. When you use reference objects in search predicates, the search code looks only at the ID value in the reference object. It matches the ID in records of the specified type with the ID you provide in the `CKReference` object.

The code sample below shows how to use a reference object to construct a query for the records in the figure above. The `listID` variable is a placeholder for the record ID of the list with the items you want to retrieve. The predicate tells the query object to search the `owningList` field of the target records and compare the reference object there with the one in the `recordToMatch` variable. Executing the query operation object returns the matching records asynchronously to the completion block you provide.

**Swift**

```swift
// Match item records with an owningList field that points to the specified list record.
let listID = listRecord.recordID
let recordToMatch = CKReference(recordID: listID, action: .deleteSelf)
let predicate = NSPredicate(format: "owningList == %@", recordToMatch)
// Create the query object.
let query = CKQuery(recordType: "Item", predicate: predicate)
let queryOp = CKQueryOperation(query: query)
queryOp.queryCompletionBlock = { (cursor, error) in
    // Process the results…
}
// Add the CKQueryOperation to a queue to execute it and process the results asynchronously.
```

**Objective-C**

```objc
// Match item records with an owningList field that points to the specified list record.
CKReference* recordToMatch = [[CKReference alloc] initWithRecordID:listID
                                                            action:CKReferenceActionDeleteSelf];
NSPredicate* predicate = [NSPredicate predicateWithFormat:@"owningList == %@", recordToMatch];
// Create the query object.
CKQuery* query = [[CKQuery alloc] initWithRecordType:@"Item" predicate:predicate];
CKQueryOperation *queryOp = [[CKQueryOperation alloc] initWithQuery:query];
[queryOp setQueryCompletionBlock:^(CKQueryCursor *nextCursor, NSError *error) {
    // Process the results…
}];
// Add the CKQueryOperation to a queue to execute it and process the results asynchronously.
```

## Topics

### Creating a Reference

- [`init(recordID:action:)`](reference/init(recordid_action_)~a9bb10.md) — Creates a reference object that points to the record with the specified ID.
- [`init(record:action:)`](reference/init(record_action_)~986d00.md) — Creates a reference object that points to the specified record object.
- [`CKRecord.Reference.Action`](reference/action-swift.typealias.md) — A type that represents additional actions that occur when deleting references.

### Getting the Reference Attributes

- [`action`](reference/action-swift.property.md) — The ownership behavior for the records.
- [`recordID`](reference/recordid.md) — The ID of the referenced record.
- [`CKRecord.ReferenceAction`](referenceaction.md) — Constants that indicate the behavior when deleting a referenced record.

### Initializers

- [`init(coder:)`](reference/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CKRecordValueProtocol`](../ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Schemas

- [Designing and Creating a CloudKit Database](../designing-and-creating-a-cloudkit-database.md) — Create a schema to store your app’s objects as records in iCloud using CloudKit.
- [Managing iCloud Containers with CloudKit Database App](../managing-icloud-containers-with-cloudkit-database-app.md) — Inspect and modify the schema and data for your app’s iCloud container.
- [`CKRecordZone`](../ckrecordzone.md) — A database partition that contains related records.
- [`CKRecord`](../ckrecord.md) — A collection of key-value pairs that store your app’s data.
- [`CKAsset`](../ckasset.md) — An external file that belongs to a record.
- [Integrating a Text-Based Schema into Your Workflow](../integrating-a-text-based-schema-into-your-workflow.md) — Define and update your schema with the CloudKit Schema Language.
