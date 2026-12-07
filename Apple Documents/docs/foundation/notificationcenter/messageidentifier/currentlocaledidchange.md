---
title: "currentLocaleDidChange"
path: /documentation/foundation/notificationcenter/messageidentifier/currentlocaledidchange
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/currentlocaledidchange
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# currentLocaleDidChange

*Type Property*

An identifier for a message about a change in current locale.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var currentLocaleDidChange: NotificationCenter.BaseMessageIdentifier<Locale.CurrentLocaleDidChangeMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`Locale.CurrentLocaleDidChangeMessage`](../../locale/currentlocaledidchangemessage.md).
