---
title: "respondByRequestingPersistableContentKeyRequest()"
path: /documentation/avfoundation/avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequest()
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequest()
kind: method
module: AVFoundation
platforms: "iOS 10.3+ (deprecated 11.2), iPadOS 10.3+ (deprecated 11.2), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# respondByRequestingPersistableContentKeyRequest()

*Instance Method*

Tells the receiver that the app requires a persistable content key request object for processing.

**Availability:** iOS 10.3+ (deprecated 11.2), iPadOS 10.3+ (deprecated 11.2), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
func respondByRequestingPersistableContentKeyRequest()
```

## Discussion

To create a key that persists across multiple playback sessions, use this method to request an [`AVPersistableContentKeyRequest`](../avpersistablecontentkeyrequest.md) object. If the underlying protocol supports persistable content keys, the delegate receives a persistable content key request via the [`contentKeySession(_:didProvide:)`](../avcontentkeysessiondelegate/contentkeysession(__didprovide_)-2wdgz~a10cfd.md) method. An [`internalInconsistencyException`](../../foundation/nsexceptionname/internalinconsistencyexception.md) is returned if your delegate does not respond to [`contentKeySession(_:didProvide:)`](../avcontentkeysessiondelegate/contentkeysession(__didprovide_)-2wdgz~a10cfd.md).

## See Also

### Responding to the content key request

- [`processContentKeyResponse(_:)`](processcontentkeyresponse(__)~dfb4b5.md) — Sends the specified content key response to the receiver for processing.
- [`processContentKeyResponseError(_:)`](processcontentkeyresponseerror(__)~8398ea.md) — Tells the receiver that the app was unable to obtain a content key response.
