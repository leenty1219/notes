---
title: "AccessoryAuthorizationResult"
path: /documentation/accessoryliveactivities/accessoryauthorizationresult
url: https://developer.apple.com/documentation/accessoryliveactivities/accessoryauthorizationresult
kind: enum
module: Accessory Live Activities
platforms: "iOS 26.5+, iPadOS 26.5+"
---

# AccessoryAuthorizationResult

*Enumeration*

Responses to the Live Activity forwarding permission prompt.

**Availability:** iOS 26.5+, iPadOS 26.5+

```swift
enum AccessoryAuthorizationResult
```

## Mentioned in

- [Receiving Live Activity updates and alerts on an accessory](receiving-live-activities-on-an-accessory.md)

## Overview

Call [`authorization(forAccessory:)`](liveactivityforwarding/authorization(foraccessory_)~f88b5a.md) to check the current forwarding authorization for an accessory without showing any UI. If the result is `.undetermined`, ask people for their permission to forward iOS system notifications and Live Activities to your accessory. For more information, see [Receiving Live Activity updates and alerts on an accessory](receiving-live-activities-on-an-accessory.md).

To ask if someone wants to update their current selection – for example, if they previously denied Live Activity forwarding – call [`presentAuthorizationSheet(forAccessory:)`](liveactivityforwarding/presentauthorizationsheet(foraccessory_)~5a8b9e.md).

## Topics

### Identifying the decision

- [`AccessoryAuthorizationResult.undetermined`](accessoryauthorizationresult/undetermined.md) — An option that indicates the system hasn’t shown the authorization prompt to the person.
- [`AccessoryAuthorizationResult.allow`](accessoryauthorizationresult/allow.md) — An option that indicates the person allows Live Activity forwarding from all apps that support them.
- [`AccessoryAuthorizationResult.limited`](accessoryauthorizationresult/limited.md) — An option that indicates the person allows Live Activities from a selected subset of apps.
- [`AccessoryAuthorizationResult.deny`](accessoryauthorizationresult/deny.md) — An option that indicates the person doesn’t allow Live Activities.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorization

- [`LiveActivityForwarding`](liveactivityforwarding.md) — A class for requesting permission to forward Live Activities to your accessory and handle them in your accessory’s data provider extension.
