---
title: "CKModifyRecordsOperation.RecordSavePolicy"
path: /documentation/cloudkit/ckmodifyrecordsoperation/recordsavepolicy
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordsoperation/recordsavepolicy
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKModifyRecordsOperation.RecordSavePolicy

*Enumeration*

Constants that indicate which policy to apply when saving records.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
enum RecordSavePolicy
```

## Topics

### Save Policies

- [`CKModifyRecordsOperation.RecordSavePolicy.ifServerRecordUnchanged`](recordsavepolicy/ifserverrecordunchanged.md) — A policy that instructs CloudKit to only proceed if the record’s change tag matches that of the server’s copy.
- [`CKModifyRecordsOperation.RecordSavePolicy.changedKeys`](recordsavepolicy/changedkeys.md) — A policy that instructs CloudKit to save only the fields of a record that contain changes.
- [`CKModifyRecordsOperation.RecordSavePolicy.allKeys`](recordsavepolicy/allkeys.md) — A policy that instructs CloudKit to save all keys of a record, even those without changes.

### Initializers

- [`init(rawValue:)`](recordsavepolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Modifying Records

- [`modifyRecords(saving:deleting:savePolicy:atomically:)`](../ckdatabase/modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md) — Modifies the specified records and returns the results to an awaiting caller.
- [`modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)`](../ckdatabase/modifyrecords(saving_deleting_savepolicy_atomically_completionhandler_)~1dc9cf.md) — Modifies the specified records and delivers the results to a completion handler.
- [`save(_:completionHandler:)`](../ckdatabase/save(__completionhandler_)-3tatz~000675.md) — Saves a specific record.
- [`delete(withRecordID:completionHandler:)`](../ckdatabase/delete(withrecordid_completionhandler_)~9f6253.md) — Deletes a specific record.
