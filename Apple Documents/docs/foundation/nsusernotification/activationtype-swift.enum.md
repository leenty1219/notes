---
title: "NSUserNotification.ActivationType"
path: /documentation/foundation/nsusernotification/activationtype-swift.enum
url: https://developer.apple.com/documentation/foundation/nsusernotification/activationtype-swift.enum
kind: enum
module: Foundation
platforms: "macOS 10.8+ (deprecated 11.0)"
---

# NSUserNotification.ActivationType

*Enumeration*

These constants describe how the user notification was activated.

**Availability:** macOS 10.8+ (deprecated 11.0)

```swift
enum ActivationType
```

## Topics

### Constants

- [`NSUserNotification.ActivationType.none`](activationtype-swift.enum/none.md) — The user did not interact with the notification alert. *(deprecated)*
- [`NSUserNotification.ActivationType.contentsClicked`](activationtype-swift.enum/contentsclicked.md) — The user clicked on the contents of the notification alert. *(deprecated)*
- [`NSUserNotification.ActivationType.actionButtonClicked`](activationtype-swift.enum/actionbuttonclicked.md) — The user clicked on the action button of the notification alert. *(deprecated)*
- [`NSUserNotification.ActivationType.replied`](activationtype-swift.enum/replied.md) — The user replied to the notification. *(deprecated)*
- [`NSUserNotification.ActivationType.additionalActionClicked`](activationtype-swift.enum/additionalactionclicked.md) — The user clicked on the additional action button of the notification alert. *(deprecated)*

### Initializers

- [`init(rawValue:)`](activationtype-swift.enum/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`NSUserNotificationDefaultSoundName`](../nsusernotificationdefaultsoundname.md) — The default notification sound. *(deprecated)*
