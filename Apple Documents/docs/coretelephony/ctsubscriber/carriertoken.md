---
title: "carrierToken"
path: /documentation/coretelephony/ctsubscriber/carriertoken
url: https://developer.apple.com/documentation/coretelephony/ctsubscriber/carriertoken
kind: property
module: Core Telephony
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+"
---

# carrierToken

*Instance Property*

A data object containing authorization information about the subscriber.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+

```swift
var carrierToken: Data? { get }
```

## Discussion

May contain `nil` if no token is available.

The carrier API obtains this token from a carrier-provided server. The token authenticates your app to a server provided by the carrier, to prove that your app is running on a device owned by the subscriber.

## See Also

### Managing the carrier token

- [`refreshCarrierToken()`](refreshcarriertoken().md) — Attempts to refresh the carrier token.
- [`CTSubscriberTokenRefreshed`](../ctsubscribertokenrefreshed.md) — The name of the notification indicating that the carrier token is available. *(deprecated)*
