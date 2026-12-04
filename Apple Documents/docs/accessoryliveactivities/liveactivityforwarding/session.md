---
title: "LiveActivityForwarding.Session"
path: /documentation/accessoryliveactivities/liveactivityforwarding/session
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/session
kind: class
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# LiveActivityForwarding.Session

*Class*

An object that represents the active connection between your data provider extension and the system.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
final class Session
```

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../receiving-live-activities-on-an-accessory.md)

## Overview

Each `Session` has one corresponding [`LiveActivityForwarding.AccessoryLiveActivitiesHandler`](accessoryliveactivitieshandler.md).

## Topics

### Working with Live Activities

- [`liveActivities`](session/liveactivities.md) — The currently active Live Activities that the accessory is authorized to receive.

## Relationships

### Conforms To

- [`AccessoryFeatureSession`](../../accessorytransportextension/accessoryfeaturesession.md)
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Live Activity forwarding

- [`LiveActivityForwarding.AccessoryLiveActivitiesHandler`](accessoryliveactivitieshandler.md) — A protocol that defines methods for handling Live Activity life cycle events in your accessory’s data provider extension.
