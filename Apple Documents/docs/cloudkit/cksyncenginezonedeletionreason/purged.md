---
title: "CKSyncEngineZoneDeletionReason.purged"
path: /documentation/cloudkit/cksyncenginezonedeletionreason/purged
url: https://developer.apple.com/documentation/cloudkit/cksyncenginezonedeletionreason/purged
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineZoneDeletionReason.purged

*Case*

The owner of the iCloud account purged your app’s data using the Settings app.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
case purged
```

## Discussion

> **Important**
>
> Upon receipt of deletions with this reason, you must delete any locally cached data and not resend it to iCloud.

## See Also

### Deletion reasons

- [`CKSyncEngineZoneDeletionReason.deleted`](deleted.md) — Your app deleted the record zone.
- [`CKSyncEngineZoneDeletionReason.encryptedDataReset`](encrypteddatareset.md) — The owner of the iCloud account reset their encrypted data.
