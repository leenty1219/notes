---
title: "CTSubscriberDelegate"
path: /documentation/coretelephony/ctsubscriberdelegate
url: https://developer.apple.com/documentation/coretelephony/ctsubscriberdelegate
kind: protocol
module: Core Telephony
platforms: "iOS 12.1+, iPadOS 12.1+, Mac Catalyst 12.1+"
---

# CTSubscriberDelegate

*Protocol*

A protocol to handle changes to subscriber information.

**Availability:** iOS 12.1+, iPadOS 12.1+, Mac Catalyst 12.1+

```swift
protocol CTSubscriberDelegate
```

## Topics

### Handling Token Updates

- [`subscriberTokenRefreshed(_:)`](ctsubscriberdelegate/subscribertokenrefreshed(__)~b4c2d1.md) — Tells the delegate the subscriber’s token refreshed.

## See Also

### Subscriber information

- [`CTSubscriber`](ctsubscriber.md) — A cellular network subscriber.
- [`CTSubscriberInfo`](ctsubscriberinfo.md) — An object that provides an array of cellular network subscribers.
