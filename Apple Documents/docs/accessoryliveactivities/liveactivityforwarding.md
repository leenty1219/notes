---
title: "LiveActivityForwarding"
path: /documentation/accessoryliveactivities/liveactivityforwarding
url: https://developer.apple.com/documentation/accessoryliveactivities/liveactivityforwarding
kind: class
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# LiveActivityForwarding

*Class*

A class for requesting permission to forward Live Activities to your accessory and handle them in your accessory’s data provider extension.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
final class LiveActivityForwarding
```

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](receiving-live-activities-on-an-accessory.md)

## Overview

Use this class from your accessory’s data provider extension.

## Topics

### Requesting Live Activity forwarding

- [`init(_:)`](liveactivityforwarding/init(__)~00a2b9.md) — Creates an object you use to manage Live Activity forwarding for your accessory.
- [`authorization(forAccessory:)`](liveactivityforwarding/authorization(foraccessory_)~f88b5a.md) — Checks whether someone permits the system to forward Live Activities to the given accessory.
- [`presentAuthorizationSheet(forAccessory:)`](liveactivityforwarding/presentauthorizationsheet(foraccessory_)~5a8b9e.md) — Presents the system UI that allows people to manage their permission to forward Live Activities to an accessory.
- [`featureID`](liveactivityforwarding/featureid.md) — A constant you use to configure your data provider extension’s capability to forward Live Activities to your accessory.

### Handling Live Activities

- [`LiveActivityForwarding.AccessoryLiveActivitiesHandler`](liveactivityforwarding/accessoryliveactivitieshandler.md) — A protocol that defines methods for handling Live Activity life cycle events in your accessory’s data provider extension.
- [`LiveActivityForwarding.Session`](liveactivityforwarding/session.md) — An object that represents the active connection between your data provider extension and the system.

## Relationships

### Conforms To

- [`AccessoryFeature`](../accessorytransportextension/accessoryfeature.md) — A protocol that defines a capability for an accessory data provider extension.
- [`AppExtensionPoint.Capability`](../extensionfoundation/appextensionpoint/capability.md) — An interface that marks a type as an extension capability.
- [`Identifiable`](../swift/identifiable.md) — A class of types whose instances hold the value of an entity with stable identity.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorization

- [`AccessoryAuthorizationResult`](accessoryauthorizationresult.md) — Responses to the Live Activity forwarding permission prompt.
