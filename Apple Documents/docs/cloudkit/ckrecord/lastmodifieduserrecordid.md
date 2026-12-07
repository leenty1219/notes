---
title: "lastModifiedUserRecordID"
path: /documentation/cloudkit/ckrecord/lastmodifieduserrecordid
url: https://developer.apple.com/documentation/cloudkit/ckrecord/lastmodifieduserrecordid
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# lastModifiedUserRecordID

*Instance Property*

The ID of the user who most recently modified the record.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
@NSCopying var lastModifiedUserRecordID: CKRecord.ID? { get }
```

## Discussion

Use this property’s value to retrieve the user record of the user who most recently modified this record. Every user of the app has a unique user record that is empty by default. Apps can add data to the user record on behalf of the user, but don’t store sensitive data in it.

## See Also

### Accessing the Record’s Metadata

- [`recordID`](recordid.md) — The unique ID of the record.
- [`recordType`](recordtype-6v7au.md) — The value that your app defines to identify the type of record.
- [`CKRecord.SystemType`](systemtype.md) — Possible values for record types of system records.
- [`creationDate`](creationdate.md) — The time when CloudKit first saves the record to the server.
- [`creatorUserRecordID`](creatoruserrecordid.md) — The ID of the user who creates the record.
- [`modificationDate`](modificationdate.md) — The most recent time that CloudKit saved the record to the server.
- [`recordChangeTag`](recordchangetag.md) — The server change token for the record.
- [`CKRecord.ID`](id.md) — An object that uniquely identifies a record in a database.
