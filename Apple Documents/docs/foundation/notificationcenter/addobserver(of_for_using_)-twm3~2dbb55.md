---
title: "addObserver(of:for:using:)"
path: /documentation/foundation/notificationcenter/addobserver(of:for:using:)-twm3
url: https://developer.apple.com/documentation/foundation/notificationcenter/addobserver(of:for:using:)-twm3
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# addObserver(of:for:using:)

*Instance Method*

Adds an observer to a center for messages delivered asynchronously with a given subject and identifier.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func addObserver<Identifier, Message>(of subject: Message.Subject, for identifier: Identifier, using observer: @escaping @Sendable (Message) async -> Void) -> NotificationCenter.ObservationToken where Identifier : NotificationCenter.MessageIdentifier, Message : NotificationCenter.AsyncMessage, Message == Identifier.MessageType, Message.Subject : AnyObject
```

## Parameters

- `subject`: The subject to observe. Specify a metatype to observe all values for a given type.
- `identifier`: An identifier representing a specific message type.
- `observer`: A closure to execute when receving a message.

## Return Value

A token representing the observation registration with the given notification center. Retain this token for as long as you need to receive messages.

## See Also

### Observing concurrency-safe notifications

- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-4d19x~fed7a3.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-90os~08d497.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and identifier.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-56bn4~6a551f.md) — Adds an observer to a center for messages delivered on the main actor with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-t1wr~2f7e08.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`addObserver(of:for:using:)`](addobserver(of_for_using_)-64uw3~2e61cb.md) — Adds an observer to a center for messages delivered asynchronously with a given subject and message type.
- [`removeObserver(_:)`](removeobserver(__)-2gmm0~21383e.md) — Stops the observation represented by the given observation token.
- [`NotificationCenter.ObservationToken`](observationtoken.md) — A unique token representing a single observer registration in a notification center.
