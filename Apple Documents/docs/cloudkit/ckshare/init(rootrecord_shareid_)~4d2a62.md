---
title: "init(rootRecord:shareID:)"
path: /documentation/cloudkit/ckshare/init(rootrecord:shareid:)
url: https://developer.apple.com/documentation/cloudkit/ckshare/init(rootrecord:shareid:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(rootRecord:shareID:)

*Initializer*

Creates a new share for the specified record and record ID.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(rootRecord: CKRecord, shareID: CKRecord.ID)
```

## Parameters

- `rootRecord`: The record to share.
- `shareID`: The [`CKRecord.ID`](../ckrecord/id.md) for the share.

## Discussion

When saving a newly created [`CKShare`](../ckshare.md), you save both the share and its [`rootRecord`](metadata/rootrecord.md) in the same [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md) batch.

## See Also

### Creating a Share

- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a share from a serialized instance.
- [`init(rootRecord:)`](init(rootrecord_)~0e3884.md) — Creates a new share for the specified record.
- [`init(recordZoneID:)`](init(recordzoneid_)~53cbd1.md) — Creates a new share for the specified record zone.
