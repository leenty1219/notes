---
title: "CTSubscriberTokenRefreshed"
path: /documentation/coretelephony/ctsubscribertokenrefreshed
url: https://developer.apple.com/documentation/coretelephony/ctsubscribertokenrefreshed
kind: var
module: Core Telephony
platforms: "iOS 7.0+ (deprecated 12.1), iPadOS 7.0+ (deprecated 12.1), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# CTSubscriberTokenRefreshed

*Global Variable*

The name of the notification indicating that the carrier token is available.

**Availability:** iOS 7.0+ (deprecated 12.1), iPadOS 7.0+ (deprecated 12.1), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
let CTSubscriberTokenRefreshed: String
```

## Discussion

The notification’s [`object`](../foundation/nsnotification/object.md) property is the [`CTSubscriber`](ctsubscriber.md) instance whose subscriber token refreshed.

## See Also

### Managing the carrier token

- [`carrierToken`](ctsubscriber/carriertoken.md) — A data object containing authorization information about the subscriber.
- [`refreshCarrierToken()`](ctsubscriber/refreshcarriertoken().md) — Attempts to refresh the carrier token.
