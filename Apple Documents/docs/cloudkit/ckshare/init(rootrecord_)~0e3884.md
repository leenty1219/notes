---
title: "init(rootRecord:)"
path: /documentation/cloudkit/ckshare/init(rootrecord:)
url: https://developer.apple.com/documentation/cloudkit/ckshare/init(rootrecord:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(rootRecord:)

*Initializer*

Creates a new share for the specified record.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
convenience init(rootRecord: CKRecord)
```

## Parameters

- `rootRecord`: The record to share.

## Discussion

When saving a newly created [`CKShare`](../ckshare.md), you save both the share and its [`rootRecord`](metadata/rootrecord.md) in the same [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md) batch.

## See Also

### Creating a Share

- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a share from a serialized instance.
- [`init(rootRecord:shareID:)`](init(rootrecord_shareid_)~4d2a62.md) — Creates a new share for the specified record and record ID.
- [`init(recordZoneID:)`](init(recordzoneid_)~53cbd1.md) — Creates a new share for the specified record zone.
