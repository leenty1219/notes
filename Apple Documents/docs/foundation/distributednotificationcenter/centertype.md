---
title: "DistributedNotificationCenter.CenterType"
path: /documentation/foundation/distributednotificationcenter/centertype
url: https://developer.apple.com/documentation/foundation/distributednotificationcenter/centertype
kind: struct
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# DistributedNotificationCenter.CenterType

*Structure*

This constant specifies the notification center type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct CenterType
```

## Topics

### Type Properties

- [`localNotificationCenterType`](centertype/localnotificationcentertype.md) — Distributes notifications to all tasks on the sender’s computer.

### Initializers

- [`init(_:)`](centertype/init(__)~00a2b9.md)
- [`init(rawValue:)`](centertype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [`DistributedNotificationCenter.Options`](options.md) — These constants specify the behavior of notifications posted using the [`postNotificationName(_:object:userInfo:options:)`](postnotificationname(__object_userinfo_options_)~893a5f.md) method.
- [`DistributedNotificationCenter.SuspensionBehavior`](suspensionbehavior.md) — These constants specify the types of notification delivery suspension behaviors.
