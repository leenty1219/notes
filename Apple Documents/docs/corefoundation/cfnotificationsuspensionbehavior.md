---
title: "CFNotificationSuspensionBehavior"
path: /documentation/corefoundation/cfnotificationsuspensionbehavior
url: https://developer.apple.com/documentation/corefoundation/cfnotificationsuspensionbehavior
kind: enum
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFNotificationSuspensionBehavior

*Enumeration*

Suspension flags that indicate how distributed notifications should be handled when the receiving application is in the background.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum CFNotificationSuspensionBehavior
```

## Overview

An application selects the suspension behavior for a given notification when it registers an observer for that notification with [`CFNotificationCenterAddObserver(_:_:_:_:_:_:)`](cfnotificationcenteraddobserver(____________)~254c57.md).

## Topics

### Constants

- [`CFNotificationSuspensionBehavior.drop`](cfnotificationsuspensionbehavior/drop.md) — The server will not queue any notifications of the specified name and object while the receiving application is in the background.
- [`CFNotificationSuspensionBehavior.coalesce`](cfnotificationsuspensionbehavior/coalesce.md) — The server will only queue the last notification of the specified name and object; earlier notifications are dropped.
- [`CFNotificationSuspensionBehavior.hold`](cfnotificationsuspensionbehavior/hold.md) — The server will hold all matching notifications until the queue has been filled (queue size determined by the server) at which point the server may flush queued notifications.
- [`CFNotificationSuspensionBehavior.deliverImmediately`](cfnotificationsuspensionbehavior/deliverimmediately.md) — The server will deliver notifications of the specified name and object whether or not the application is in the background. When a notification with this suspension behavior is matched, it has the effect of first flushing any queued noti...

### Initializers

- [`init(rawValue:)`](cfnotificationsuspensionbehavior/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Constants

- [Notification Posting Options](1569610-notification-posting-options.md) — Possible options when posting notifications.
