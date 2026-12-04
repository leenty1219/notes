---
title: "CKRecord.ReferenceAction.deleteSelf"
path: /documentation/cloudkit/ckrecord/referenceaction/deleteself
url: https://developer.apple.com/documentation/cloudkit/ckrecord/referenceaction/deleteself
kind: case
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecord.ReferenceAction.deleteSelf

*Case*

A reference action that cascades deletions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
case deleteSelf
```

## Discussion

CloudKit deletes any records that contain `CKReference` objects pointing to the current record. The deletion of the additional records can trigger further deletions as the action cascades. The deletions are asynchronous in the default zone and immediate in a custom zone.

## See Also

### Deletion Reference Actions

- [`CKRecord.ReferenceAction.none`](none.md) — A reference action that has no cascading behavior.
