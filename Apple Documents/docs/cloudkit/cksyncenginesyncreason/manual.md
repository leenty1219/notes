---
title: "CKSyncEngineSyncReason.manual"
path: /documentation/cloudkit/cksyncenginesyncreason/manual
url: https://developer.apple.com/documentation/cloudkit/cksyncenginesyncreason/manual
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# CKSyncEngineSyncReason.manual

*Case*

A manual sync operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
case manual
```

## Discussion

The sync engine uses this reason only when your app invokes the [`fetchChangesWithCompletionHandler:`](../cksyncengine-4b4w9/fetchchangeswithcompletionhandler_~014233.md) and [`sendChangesWithCompletionHandler:`](../cksyncengine-4b4w9/sendchangeswithcompletionhandler_~6977cd.md) methods and their variants.

## See Also

### Sync reasons

- [`CKSyncEngineSyncReason.scheduled`](scheduled.md) — The sync engine automatically scheduled this sync.
