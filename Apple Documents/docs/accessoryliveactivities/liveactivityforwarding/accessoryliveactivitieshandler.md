---
title: "LiveActivityForwarding.AccessoryLiveActivitiesHandler"
path: /documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding/accessoryliveactivitieshandler
kind: protocol
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# LiveActivityForwarding.AccessoryLiveActivitiesHandler

*Protocol*

A protocol that defines methods for handling Live Activity life cycle events in your accessory’s data provider extension.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
protocol AccessoryLiveActivitiesHandler : Sendable
```

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](../receiving-live-activities-on-an-accessory.md)

## Overview

Implement this protocol to receive forwarded Live Activity content and life cycle updates in your [`AccessoryDataProvider`](../../accessorytransportextension/accessorydataprovider.md) extension.

Each `AccessoryLiveActivitiesHandler` object has one corresponding [`LiveActivityForwarding.Session`](session.md).

## Topics

### Managing the session life cycle

- [`activate(for:)`](accessoryliveactivitieshandler/activate(for_)~86a3fb.md) — Establishes communication between the data provider extension and the system.
- [`sessionInvalidated()`](accessoryliveactivitieshandler/sessioninvalidated().md) — Indicates that the system invalidated the session and stopped sending Live Activity updates.

### Receiving Live Activity updates

- [`activityUpdated(_:)`](accessoryliveactivitieshandler/activityupdated(__)~08806b.md) — Provides an updated Live Activity.
- [`activityUpdatedForAlert(_:)`](accessoryliveactivitieshandler/activityupdatedforalert(__)~d0f344.md) — Provides an updated Live Activity and requests confirmation that the accessory displayed an alert.

### Receiving data from your accessory

- [`messageReceived(_:)`](accessoryliveactivitieshandler/messagereceived(__)~012fbf.md) — Delivers a message from the paired accessory to your data provider extension.

## Relationships

### Inherits From

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Live Activity forwarding

- [`LiveActivityForwarding.Session`](session.md) — An object that represents the active connection between your data provider extension and the system.
