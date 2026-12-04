---
title: "download(_:canAuthenticateAgainstProtectionSpace:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:canauthenticateagainstprotectionspace:)
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:canauthenticateagainstprotectionspace:)
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:canAuthenticateAgainstProtectionSpace:)

*Instance Method*

Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.

**Availability:** macOS 10.2+

```swift
optional func download(_ connection: NSURLDownload, canAuthenticateAgainstProtectionSpace protectionSpace: URLProtectionSpace) -> Bool
```

## Parameters

- `connection`: The download sending the message.
- `protectionSpace`: The protection space that generates an authentication challenge.

## Discussion

This method is called before [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md), allowing the delegate to inspect a protection space before attempting to authenticate against it. By returning [`true`](../../swift/true.md), the delegate indicates that it can handle the form of authentication, which it does in the subsequent call to [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md). Not implementing this method is the same as returning [`false`](../../swift/false.md), in which case default authentication handling is used.

## See Also

### Download Authentication

- [`download(_:didCancel:)`](download(__didcancel_)~069c27.md) — Sent if an authentication challenge is canceled due to the protocol implementation encountering an error.
- [`download(_:didReceive:)`](download(__didreceive_)-1pc0v~862600.md) — Sent when the URL download must authenticate a challenge in order to download the request.
- [`downloadShouldUseCredentialStorage(_:)`](downloadshouldusecredentialstorage(__)~13d5d7.md) — Sent to determine whether the URL loader should consult the credential storage to authenticate the download.
