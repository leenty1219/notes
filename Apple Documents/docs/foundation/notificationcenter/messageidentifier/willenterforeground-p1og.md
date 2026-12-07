---
title: "willEnterForeground"
path: /documentation/foundation/notificationcenter/messageidentifier/willenterforeground-p1og
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/willenterforeground-p1og
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# willEnterForeground

*Type Property*

An identifier for a message about a host app preparing to run in the foreground.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var willEnterForeground: NotificationCenter.BaseMessageIdentifier<NSExtensionContext.WillEnterForegroundMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`NSExtensionContext.WillEnterForegroundMessage`](../../nsextensioncontext/willenterforegroundmessage.md).

## See Also

### Identifying extension messages

- [`didBecomeActive`](didbecomeactive-79dvm.md) — An identifier for a message about a host app moving from the inactive to the active state.
- [`willResignActive`](willresignactive-9z4xc.md) — An identifier for a message about a host app moving from the active to the inactive state.
- [`didEnterBackground`](didenterbackground-5gdtk.md) — An identifier for a message about a host app beginning to run in the background.
