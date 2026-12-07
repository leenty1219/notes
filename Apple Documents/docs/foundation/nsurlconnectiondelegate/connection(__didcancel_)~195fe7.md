---
title: "connection(_:didCancel:)"
path: /documentation/foundation/nsurlconnectiondelegate/connection(_:didcancel:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate/connection(_:didcancel:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# connection(_:didCancel:)

*Instance Method*

Sent when a connection cancels an authentication challenge.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func connection(_ connection: NSURLConnection, didCancel challenge: URLAuthenticationChallenge)
```

## Parameters

- `connection`: The connection sending the message.
- `challenge`: The challenge that was canceled.

## See Also

### Connection Authentication

- [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) — Tells the delegate that the connection will send a request for an authentication challenge.
- [`connection(_:canAuthenticateAgainstProtectionSpace:)`](connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication. *(deprecated)*
- [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md) — Sent when a connection must authenticate a challenge in order to download its request. *(deprecated)*
- [`connectionShouldUseCredentialStorage(_:)`](connectionshouldusecredentialstorage(__)~a042c4.md) — Sent to determine whether the URL loader should use the credential storage for authenticating the connection.
