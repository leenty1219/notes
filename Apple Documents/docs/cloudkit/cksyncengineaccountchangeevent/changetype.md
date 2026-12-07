---
title: "changeType"
path: /documentation/cloudkit/cksyncengineaccountchangeevent/changetype
url: https://developer.apple.com/documentation/cloudkit/cksyncengineaccountchangeevent/changetype
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# changeType

*Instance Property*

The iCloud account’s change type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
@property (nonatomic, assign, readonly) CKSyncEngineAccountChangeType changeType;
```

## See Also

### Understanding the change

- [`CKSyncEngineAccountChangeType`](../cksyncengineaccountchangetype.md) — Describes a change to the device’s iCloud account.
- [`previousUser`](previoususer.md) — The previous iCloud account’s record identifier.
- [`currentUser`](currentuser.md) — The current iCloud account’s record identifier.
