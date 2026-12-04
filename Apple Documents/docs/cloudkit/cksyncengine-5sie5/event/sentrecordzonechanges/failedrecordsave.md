---
title: "CKSyncEngine.Event.SentRecordZoneChanges.FailedRecordSave"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges/failedrecordsave
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges/failedrecordsave
kind: struct
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.SentRecordZoneChanges.FailedRecordSave

*Structure*

A type that describes an unsuccessful attempt to modify a single record.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
struct FailedRecordSave
```

## Topics

### Accessing the record

- [`record`](failedrecordsave/record.md) — The record that CloudKit is unable to modify.

### Accessing the error

- [`error`](failedrecordsave/error.md) — An error that describes the reason for the unsuccessful attempt to modify the associated record.

### Debugging the type

- [`description`](failedrecordsave/description.md) — A textual description of the type that’s suitable for logging.

### Default Implementations

- [CustomStringConvertible Implementations](failedrecordsave/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing failed changes

- [`failedRecordDeletes`](failedrecorddeletes.md) — The unique identifiers of the records CloudKit is unable to delete, and the reasons why.
- [`failedRecordSaves`](failedrecordsaves.md) — The records that CloudKit is unable to modify.
