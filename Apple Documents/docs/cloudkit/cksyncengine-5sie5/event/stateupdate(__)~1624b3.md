---
title: "CKSyncEngine.Event.stateUpdate(_:)"
path: /documentation/cloudkit/cksyncengine-5sie5/event/stateupdate(_:)
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/event/stateupdate(_:)
kind: case
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine.Event.stateUpdate(_:)

*Case*

The sync engine updated its state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
case stateUpdate(CKSyncEngine.Event.StateUpdate)
```

## Discussion

You should persist it locally.

## See Also

### State updates

- [`CKSyncEngine.Event.StateUpdate`](stateupdate.md) — The sync engine state was updated, and you should persist it locally.
