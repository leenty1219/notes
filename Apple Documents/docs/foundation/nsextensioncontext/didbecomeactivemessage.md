---
title: "NSExtensionContext.DidBecomeActiveMessage"
path: /documentation/foundation/nsextensioncontext/didbecomeactivemessage
url: https://developer.apple.com/documentation/foundation/nsextensioncontext/didbecomeactivemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NSExtensionContext.DidBecomeActiveMessage

*Structure*

A message the system sends when the extension’s host app moves from the inactive to the active state.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct DidBecomeActiveMessage
```

## Overview

You can use this message to adjust your extension’s activity when the host app becomes active.

Observe this message with the identifier [`didBecomeActive`](../notificationcenter/messageidentifier/didbecomeactive-79dvm.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`NSExtensionContext`](../nsextensioncontext.md).

This message interoperates with the notification [`NSExtensionHostDidBecomeActive`](../nsnotification/name-swift.struct/nsextensionhostdidbecomeactive.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message for a host app becoming active

- [`init()`](didbecomeactivemessage/init().md) — Creates a message for a host app becoming active.

## Relationships

### Conforms To

- [`NotificationCenter.MainActorMessage`](../notificationcenter/mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`NSExtensionContext.WillResignActiveMessage`](willresignactivemessage.md) — A message the system sends when the extension’s host app moves from the active to the inactive state.
- [`NSExtensionContext.DidEnterBackgroundMessage`](didenterbackgroundmessage.md) — A message the system sends when the extension’s host app begins running in the background.
- [`NSExtensionContext.WillEnterForegroundMessage`](willenterforegroundmessage.md) — A message the system sends when the extension’s host app begins running in the foreground.
