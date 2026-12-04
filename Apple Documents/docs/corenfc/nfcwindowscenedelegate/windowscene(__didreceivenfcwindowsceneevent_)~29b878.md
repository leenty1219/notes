---
title: "windowScene(_:didReceiveNFCWindowSceneEvent:)"
path: /documentation/corenfc/nfcwindowscenedelegate/windowscene(_:didreceivenfcwindowsceneevent:)
url: https://developer.apple.com/documentation/corenfc/nfcwindowscenedelegate/windowscene(_:didreceivenfcwindowsceneevent:)
kind: method
module: CoreNFC
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+"
---

# windowScene(_:didReceiveNFCWindowSceneEvent:)

*Instance Method*

Informs your app that the system has received an NFC-related event.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+

```swift
func windowScene(_ windowScene: UIWindowScene, didReceiveNFCWindowSceneEvent event: NFCWindowSceneEvent)
```

## Parameters

- `windowScene`: A scene in your app that handles the event.
- `event`: The NFC-related event that triggered the delegate callback.

## See Also

### Handling events

- [`NFCWindowSceneEvent`](../nfcwindowsceneevent.md) — An NFC-related event that your app uses to update its user interface.
