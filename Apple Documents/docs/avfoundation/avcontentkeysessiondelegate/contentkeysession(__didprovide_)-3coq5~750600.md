---
title: "contentKeySession(_:didProvide:)"
path: /documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:)-3coq5
url: https://developer.apple.com/documentation/avfoundation/avcontentkeysessiondelegate/contentkeysession(_:didprovide:)-3coq5
kind: method
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# contentKeySession(_:didProvide:)

*Instance Method*

Provides the receiver with a new content key request object.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
func contentKeySession(_ session: AVContentKeySession, didProvide keyRequest: AVContentKeyRequest)
```

## Parameters

- `session`: The content key session that is providing the new content key request.
- `keyRequest`: The request for a new content key.

## See Also

### Providing new content key requests

- [`contentKeySession(_:didProvideRenewingContentKeyRequest:)`](contentkeysession(__didproviderenewingcontentkeyrequest_)~06c3f7.md) — Provides the receiver with a new content key request object for the renewal of an existing content key.
- [`contentKeySession(_:didProvide:)`](contentkeysession(__didprovide_)-2wdgz~a10cfd.md) — Provides the receiver with a new content key request object to process a persistable content key.
