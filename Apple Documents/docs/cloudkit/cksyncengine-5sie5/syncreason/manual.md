---
title: "CKSyncEngine.SyncReason.manual"
path: /documentation/cloudkit/cksyncengine-5sie5/syncreason/manual
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/syncreason/manual
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.SyncReason.manual

*Case*

A manual sync operation.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case manual
```

## Discussion

The sync engine uses this reason only when your app invokes the [`fetchChanges(_:)`](../fetchchanges(__)~bc46f3.md) and [`sendChanges(_:)`](../sendchanges(__)~bacb21.md) methods.

## See Also

### Sync reasons

- [`CKSyncEngine.SyncReason.scheduled`](scheduled.md) — The sync engine automatically scheduled this sync.
