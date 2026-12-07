---
title: "HTTPCookieStorage.CookiesChangedMessage"
path: /documentation/foundation/httpcookiestorage/cookieschangedmessage
url: https://developer.apple.com/documentation/foundation/httpcookiestorage/cookieschangedmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HTTPCookieStorage.CookiesChangedMessage

*Structure*

A message a cookie storage instance sends when its cookies change.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CookiesChangedMessage
```

## Overview

Observe this message with the identifier [`cookiesChanged`](../notificationcenter/messageidentifier/cookieschanged.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`HTTPCookieStorage`](../httpcookiestorage.md).

This message interoperates with the notification [`NSHTTPCookieManagerCookiesChanged`](../nsnotification/name-swift.struct/nshttpcookiemanagercookieschanged.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](cookieschangedmessage/init().md) — Creates a message that the cookies in a cookie storage instance changed.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Tracking cookie storage changes

- [`NSHTTPCookieManagerCookiesChanged`](../nsnotification/name-swift.struct/nshttpcookiemanagercookieschanged.md) — A notification posted when the cookies stored in the cookie storage have changed.
- [`NSHTTPCookieManagerAcceptPolicyChanged`](../nsnotification/name-swift.struct/nshttpcookiemanageracceptpolicychanged.md) — A notification posted when the acceptance policy of the cookie storage has changed. *(deprecated)*
