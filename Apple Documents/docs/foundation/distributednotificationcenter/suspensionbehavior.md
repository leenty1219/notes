---
title: "DistributedNotificationCenter.SuspensionBehavior"
path: /documentation/foundation/distributednotificationcenter/suspensionbehavior
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/suspensionbehavior
kind: enum
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# DistributedNotificationCenter.SuspensionBehavior

*Enumeration*

These constants specify the types of notification delivery suspension behaviors.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
enum SuspensionBehavior
```

## Topics

### Constants

- [`DistributedNotificationCenter.SuspensionBehavior.drop`](suspensionbehavior/drop.md) — The server doesn’t queue any notifications with this name and object until the notification center resumes notification delivery.
- [`DistributedNotificationCenter.SuspensionBehavior.coalesce`](suspensionbehavior/coalesce.md) — The server only queues the last notification of the specified name and object; earlier notifications are dropped. In cover methods for which suspension behavior is not an explicit argument, `NSNotificationSuspensionBehaviorCoalesce` is t...
- [`DistributedNotificationCenter.SuspensionBehavior.hold`](suspensionbehavior/hold.md) — The server holds all matching notifications until the queue has been filled (queue size determined by the server), at which point the server may flush queued notifications.
- [`DistributedNotificationCenter.SuspensionBehavior.deliverImmediately`](suspensionbehavior/deliverimmediately.md)

### Initializers

- [`init(rawValue:)`](suspensionbehavior/init(rawvalue_)~856649.md)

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

- [`DistributedNotificationCenter.Options`](options.md) — These constants specify the behavior of notifications posted using the [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) method.
- [`DistributedNotificationCenter.CenterType`](centertype.md) — This constant specifies the notification center type.
