---
title: "handleEvent(_:syncEngine:)"
path: /documentation/cloudkit/cksyncenginedelegate-1q7g8/handleevent(_:syncengine:)
url: https://developer.apple.com/documentation/cloudkit/cksyncenginedelegate-1q7g8/handleevent(_:syncengine:)
kind: method
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# handleEvent(_:syncEngine:)

*Instance Method*

Tells the delegate to handle the specified sync event.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
func handleEvent(_ event: CKSyncEngine.Event, syncEngine: CKSyncEngine) async
```

## Parameters

- `event`: Information about the event. An event may occur for a number of reasons, such as when new data is available or when the device’s iCloud account changes. For more information, see [`CKSyncEngine.Event`](../cksyncengine-5sie5/event.md).
- `syncEngine`: The sync engine that generates the event.

## Discussion

> **Important**
>
> On receipt of a [`CKSyncEngine.Event.stateUpdate(_:)`](../cksyncengine-5sie5/event/stateupdate(__)~1624b3.md) event, you must persist the attached state to disk alongside your app data. The sync engine requires you to provide it with the most recent serialized state at initialization, and it’s your responsibility to make sure this is available across app launches.

The sync engine provides events serially; your delegate won’t receive the subsequent event until it finishes processing the current one and returns from this method.

## See Also

### Handling sync events

- [`CKSyncEngine.Event`](../cksyncengine-5sie5/event.md) — Describes an event that occurs during a sync operation.
- [`CKSyncEngineEventType`](../cksyncengineeventtype.md) — Describes an event that occurs during a sync operation.
