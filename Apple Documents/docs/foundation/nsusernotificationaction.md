---
title: "NSUserNotificationAction"
path: /documentation/foundation/nsusernotificationaction
url: https://developer.apple.com/documentation/foundation/nsusernotificationaction
kind: class
module: Foundation
platforms: "macOS 10.10+ (deprecated 11.0)"
---

# NSUserNotificationAction

*Class*

An action that the user can take in response to receiving a notification.

**Availability:** macOS 10.10+ (deprecated 11.0)

```swift
class NSUserNotificationAction
```

## Overview

User notifications can specify one or more actions to show to the user by using the [`additionalActivationAction`](nsusernotification/additionalactivationaction.md) or [`additionalActions`](nsusernotification/additionalactions.md) properties. [`NSUserNotificationAction`](nsusernotificationaction.md) objects contain the localized title shown to the user and an identifier used to differentiate between presented actions.

## Topics

### Creating User Notification Actions

- [`init(identifier:title:)`](nsusernotificationaction/init(identifier_title_)~81ce07.md) — Creates a user notification action with a specified identifier and title. *(deprecated)*

### Getting the Identifier and Title

- [`identifier`](nsusernotificationaction/identifier.md) — The identifier for the user notification action. *(deprecated)*
- [`title`](nsusernotificationaction/title.md) — The localized title shown to the user. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### User Notifications

- [`NSUserNotification`](nsusernotification.md) — A notification that can be scheduled for display in the notification center. *(deprecated)*
- [`NSUserNotificationCenter`](nsusernotificationcenter.md) — An object that delivers notifications from apps to the user. *(deprecated)*
- [`NSUserNotificationCenterDelegate`](nsusernotificationcenterdelegate.md) — An interface that enables customizing the behavior of the default notification center.
