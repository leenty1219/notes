---
title: "stateSerialization"
path: /documentation/cloudkit/cksyncengine-5sie5/configuration/stateserialization
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5/configuration/stateserialization
kind: property
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# stateSerialization

*Instance Property*

The sync engine’s serialized state.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
var stateSerialization: CKSyncEngine.State.Serialization?
```

## Discussion

This property returns the value you specify for the initializer’s `stateSerialization` parameter. If you choose to set this property after initialization, assign the state from the most recent [`CKSyncEngine.Event.stateUpdate(_:)`](../event/stateupdate(__)~1624b3.md) event handled by your delegate. However, if this is the first initialization of the associated sync engine, specify `nil` instead.

The default value is `nil`.

## See Also

### Managing attributes

- [`automaticallySync`](automaticallysync.md) — A Boolean value that determines whether the engine syncs automatically.
- [`database`](database.md) — The associated database.
- [`subscriptionID`](subscriptionid.md) — The subscription identifier for the associated database.
