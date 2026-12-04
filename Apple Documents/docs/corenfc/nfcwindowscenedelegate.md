---
title: "NFCWindowSceneDelegate"
path: /documentation/corenfc/nfcwindowscenedelegate
url: https://developer.apple.com/documentation/corenfc/nfcwindowscenedelegate
kind: protocol
module: CoreNFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# NFCWindowSceneDelegate

*Protocol*

A protocol to notify your app’s user interface about NFC-related events.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
protocol NFCWindowSceneDelegate
```

## Overview

When the device is eligible to receive NFC-related events, use this protocol to update your user interface. The received [`NFCWindowSceneEvent`](nfcwindowsceneevent.md) indicates whether the event represents the presence of a card reader or a gesture to initiate a contactless transaction by the person using the app.

You typically add conformance to this protocol in your app’s main scene delegate, where you already conform to [`UIWindowSceneDelegate`](../uikit/uiwindowscenedelegate.md).

## Topics

### Handling events

- [`windowScene(_:didReceiveNFCWindowSceneEvent:)`](nfcwindowscenedelegate/windowscene(__didreceivenfcwindowsceneevent_)~29b878.md) — Informs your app that the system has received an NFC-related event.
- [`NFCWindowSceneEvent`](nfcwindowsceneevent.md) — An NFC-related event that your app uses to update its user interface.

## See Also

### NFC window scenes

- [`NFCWindowSceneEvent`](nfcwindowsceneevent.md) — An NFC-related event that your app uses to update its user interface.
