---
title: "respondByRequestingPersistableContentKeyRequestAndReturnError()"
path: /documentation/avfoundation/avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequestandreturnerror()
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/respondbyrequestingpersistablecontentkeyrequestandreturnerror()
kind: method
module: AVFoundation
platforms: "iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+"
---

# respondByRequestingPersistableContentKeyRequestAndReturnError()

*Instance Method*

Tells the receiver that the app requires a persistable content key request object for processing.

**Availability:** iOS 11.2+, iPadOS 11.2+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 17.0+, visionOS 1.0+, watchOS 7.0+

```swift
func respondByRequestingPersistableContentKeyRequestAndReturnError() throws
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func respondByRequestingPersistableContentKeyRequest() throws
```
*Platforms: macOS, tvOS, visionOS, watchOS*

## Discussion

To create a key that persists across multiple playback sessions, use this method to request an [`AVPersistableContentKeyRequest`](../avpersistablecontentkeyrequest.md) object. If the underlying protocol supports persistable content keys, the delegate receives a persistable content key request via the [`contentKeySession(_:didProvide:)`](../avcontentkeysessiondelegate/contentkeysession(__didprovide_)-2wdgz~a10cfd.md) method. An [`internalInconsistencyException`](../../foundation/nsexceptionname/internalinconsistencyexception.md) is returned if your delegate does not respond to [`contentKeySession(_:didProvide:)`](../avcontentkeysessiondelegate/contentkeysession(__didprovide_)-2wdgz~a10cfd.md).
