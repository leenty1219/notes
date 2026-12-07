---
title: "cookiesChanged"
path: /documentation/foundation/notificationcenter/messageidentifier/cookieschanged
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/cookieschanged
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# cookiesChanged

*Type Property*

An identifier for a message about a cookie storage instance’s cookies changing.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var cookiesChanged: NotificationCenter.BaseMessageIdentifier<HTTPCookieStorage.CookiesChangedMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`HTTPCookieStorage.CookiesChangedMessage`](../../httpcookiestorage/cookieschangedmessage.md).
