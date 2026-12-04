---
title: "contentKeySession(_:didProvideRenewingContentKeyRequest:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didproviderenewingcontentkeyrequest:)
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didproviderenewingcontentkeyrequest:)
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# contentKeySession(_:didProvideRenewingContentKeyRequest:)

*Instance Method*

Provides the receiver with a new content key request object for the renewal of an existing content key.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
optional func contentKeySession(_ session: AVContentKeySession, didProvideRenewingContentKeyRequest keyRequest: AVContentKeyRequest)
```

## Parameters

- `session`: The content key session that is providing the new content key request.
- `keyRequest`: The request for the renewal of a previous content key.

## See Also

### Providing new content key requests

- [`contentKeySession(_:didProvide:)`](contentkeysession(__didprovide_)-3coq5~750600.md) — Provides the receiver with a new content key request object.
- [`contentKeySession(_:didProvide:)`](contentkeysession(__didprovide_)-2wdgz~a10cfd.md) — Provides the receiver with a new content key request object to process a persistable content key.
