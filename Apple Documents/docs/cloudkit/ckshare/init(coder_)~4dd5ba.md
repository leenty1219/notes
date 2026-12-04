---
title: "init(coder:)"
path: /documentation/cloudkit/ckshare/init(coder:)
url: https://developer.apple.com/documentation/cloudkit/ckshare/init(coder:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# init(coder:)

*Initializer*

Creates a share from a serialized instance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
init(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The coder to use when deserializing the share.

## Discussion

When saving a newly created [`CKShare`](../ckshare.md), you must save the share and its [`rootRecord`](metadata/rootrecord.md) in the same [`CKModifyRecordsOperation`](../ckmodifyrecordsoperation.md) batch.

## See Also

### Creating a Share

- [`init(rootRecord:)`](init(rootrecord_)~0e3884.md) — Creates a new share for the specified record.
- [`init(rootRecord:shareID:)`](init(rootrecord_shareid_)~4d2a62.md) — Creates a new share for the specified record and record ID.
- [`init(recordZoneID:)`](init(recordzoneid_)~53cbd1.md) — Creates a new share for the specified record zone.
