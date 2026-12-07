---
title: "ActivityState"
path: /documentation/activitykit/activitystate
url: https://developer.apple.com/documentation/activitykit/activitystate
kind: enum
module: ActivityKit
platforms: "iOS 16.1+, iPadOS 16.1+"
---

# ActivityState

*Enumeration*

The enum that describes the state of a Live Activity in its life cycle.

**Availability:** iOS 16.1+, iPadOS 16.1+

```swift
enum ActivityState
```

## Mentioned in

- [Displaying live data with Live Activities](displaying-live-data-with-live-activities.md)

## Topics

### Live Activity states

- [`ActivityState.active`](activitystate/active.md) — The Live Activity is active, visible, and can receive content updates.
- [`ActivityState.dismissed`](activitystate/dismissed.md) — The Live Activity ended and is no longer visible because a person or the system removed it.
- [`ActivityState.pending`](activitystate/pending.md) — The Live Activity is scheduled to start at a specified date but hasn’t started yet.
- [`ActivityState.stale`](activitystate/stale.md) — The Live Activity content is out of date and needs an update.
- [`ActivityState.ended`](activitystate/ended.md) — The Live Activity is visible, but a person, the app, or the system ended it, and it won’t update its content anymore.

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing the Live Activity life cycle

- [`activityState`](activity/activitystate.md) — The current state of a Live Activity in its life cycle.
- [`activityStateUpdates`](activity/activitystateupdates-swift.property.md) — An asynchronous sequence you use to observe activity state changes.
- [`Activity.ActivityStateUpdates`](activity/activitystateupdates-swift.struct.md) — A structure that offers functionality to observe state changes of a Live Activity.
