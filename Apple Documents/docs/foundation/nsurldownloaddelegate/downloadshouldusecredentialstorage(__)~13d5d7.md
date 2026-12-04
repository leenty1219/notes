---
title: "downloadShouldUseCredentialStorage(_:)"
path: /documentation/foundation/nsurldownloaddelegate/downloadshouldusecredentialstorage(_:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/downloadshouldusecredentialstorage(_:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# downloadShouldUseCredentialStorage(_:)

*Instance Method*

Sent to determine whether the URL loader should consult the credential storage to authenticate the download.

**Availability:** macOS 10.2+

```swift
optional func downloadShouldUseCredentialStorage(_ download: NSURLDownload) -> Bool
```

## Parameters

- `download`: The connection sending the message.

## Discussion

This method is called before any attempt to authenticate is made.  By returning [`false`](../../swift/false.md), the delegate tells the download not to consult the credential storage and makes itself responsible for providing credentials for any authentication challenges.  Not implementing this method is the same as returing [`true`](../../swift/true.md). The delegate is free to consult the credential storage itself when it receives a [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md) message.

## See Also

### Download Authentication

- [`download(_:canAuthenticateAgainstProtectionSpace:)`](download(__canauthenticateagainstprotectionspace_)~7ad9c1.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.
- [`download(_:didCancel:)`](download(__didcancel_)~069c27.md) — Sent if an authentication challenge is canceled due to the protocol implementation encountering an error.
- [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md) — Sent when the URL download must authenticate a challenge in order to download the request.
