---
title: "contentKeySession(_:didProvide:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:)-2wdgz
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:)-2wdgz
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# contentKeySession(_:didProvide:)

*Instance Method*

Provides the receiver with a new content key request object to process a persistable content key.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
optional func contentKeySession(_ session: AVContentKeySession, didProvide keyRequest: AVPersistableContentKeyRequest)
```

## Parameters

- `session`: The content key session that is providing the new persistable content key request.
- `keyRequest`: The request for a new persistable content key.

## See Also

### Providing new content key requests

- [`contentKeySession(_:didProvide:)`](contentkeysession(__didprovide_)-3coq5~750600.md) — Provides the receiver with a new content key request object.
- [`contentKeySession(_:didProvideRenewingContentKeyRequest:)`](contentkeysession(__didproviderenewingcontentkeyrequest_)~06c3f7.md) — Provides the receiver with a new content key request object for the renewal of an existing content key.
