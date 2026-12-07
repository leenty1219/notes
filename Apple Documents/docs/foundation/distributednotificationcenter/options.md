---
title: "DistributedNotificationCenter.Options"
path: /documentation/foundation/distributednotificationcenter/options
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/options
kind: struct
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# DistributedNotificationCenter.Options

*Structure*

These constants specify the behavior of notifications posted using the [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) method.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct Options
```

## Topics

### Constants

- [`NSNotificationDeliverImmediately`](../nsnotificationdeliverimmediately.md) — When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state. When not set, allows the normal suspension behavior of notification observers to take place.
- [`deliverImmediately`](options/deliverimmediately.md) — When set, the notification is delivered immediately to all observers, regardless of their suspension behavior or suspension state.
- [`NSNotificationPostToAllSessions`](../nsnotificationposttoallsessions.md) — When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.
- [`postToAllSessions`](options/posttoallsessions.md) — When set, the notification is posted to all sessions. When not set, the notification is sent only to applications within the same login session as the posting task.

### Initializers

- [`init(rawValue:)`](options/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [`DistributedNotificationCenter.CenterType`](centertype.md) — This constant specifies the notification center type.
- [`DistributedNotificationCenter.SuspensionBehavior`](suspensionbehavior.md) — These constants specify the types of notification delivery suspension behaviors.
