---
title: "failedRecordSaves"
path: /documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges/failedrecordsaves
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/sentrecordzonechanges/failedrecordsaves
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# failedRecordSaves

*Instance Property*

The records that CloudKit is unable to modify.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
let failedRecordSaves: [CKSyncEngine.Event.SentRecordZoneChanges.FailedRecordSave]
```

## See Also

### Accessing failed changes

- [`failedRecordDeletes`](failedrecorddeletes.md) — The unique identifiers of the records CloudKit is unable to delete, and the reasons why.
- [`CKSyncEngine.Event.SentRecordZoneChanges.FailedRecordSave`](failedrecordsave.md) — A type that describes an unsuccessful attempt to modify a single record.
