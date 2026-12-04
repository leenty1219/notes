---
title: "download(_:didCancel:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:didcancel:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:didcancel:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:didCancel:)

*Instance Method*

Sent if an authentication challenge is canceled due to the protocol implementation encountering an error.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, didCancel challenge: URLAuthenticationChallenge)
```

## Parameters

- `download`: The URL download object sending the message.
- `challenge`: The authentication challenge that caused the download object to cancel the download.

## Discussion

If the delegate receives this message the download will fail and the delegate will receive a [`download(_:didFailWithError:)`](download(__didfailwitherror_)~116a0e.md) message.

## See Also

### Download Authentication

- [`download(_:canAuthenticateAgainstProtectionSpace:)`](download(__canauthenticateagainstprotectionspace_)~7ad9c1.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.
- [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md) — Sent when the URL download must authenticate a challenge in order to download the request.
- [`downloadShouldUseCredentialStorage(_:)`](downloadshouldusecredentialstorage(__)~13d5d7.md) — Sent to determine whether the URL loader should consult the credential storage to authenticate the download.
