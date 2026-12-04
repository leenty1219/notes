---
title: "connection(_:canAuthenticateAgainstProtectionSpace:)"
path: /documentation/foundation/nsurlconnectiondelegate/connection(_:canauthenticateagainstprotectionspace:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate/connection(_:canauthenticateagainstprotectionspace:)
kind: method
module: Foundation
platforms: "iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# connection(_:canAuthenticateAgainstProtectionSpace:)

*Instance Method*

Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.

**Availability:** iOS 3.0+ (deprecated 8.0), iPadOS 3.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.6+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func connection(_ connection: NSURLConnection, canAuthenticateAgainstProtectionSpace protectionSpace: URLProtectionSpace) -> Bool
```

## Parameters

- `connection`: The connection sending the message.
- `protectionSpace`: The protection space that generates an authentication challenge.

## Return Value

[`true`](../../swift/true.md) if the delegate if able to respond to a protection space’s form of authentication, otherwise [`false`](../../swift/false.md).

## Discussion

This method is called before [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md), allowing the delegate to inspect a protection space before attempting to authenticate against it. By returning [`true`](../../swift/true.md), the delegate indicates that it can handle the form of authentication, which it does in the subsequent call to [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md). If the delegate returns [`false`](../../swift/false.md), the system attempts to use the user’s keychain to authenticate. If your delegate does not implement this method and the protection space uses client certificate authentication or server trust authentication, the system behaves as if you returned [`false`](../../swift/false.md). The system behaves as if you returned [`true`](../../swift/true.md) for all other authentication methods.

> **Note**
>
>  This method is not called if the delegate implements the [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) method.

## See Also

### Connection Authentication

- [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) — Tells the delegate that the connection will send a request for an authentication challenge.
- [`connection(_:didCancel:)`](connection(__didcancel_)~195fe7.md) — Sent when a connection cancels an authentication challenge. *(deprecated)*
- [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md) — Sent when a connection must authenticate a challenge in order to download its request. *(deprecated)*
- [`connectionShouldUseCredentialStorage(_:)`](connectionshouldusecredentialstorage(__)~a042c4.md) — Sent to determine whether the URL loader should use the credential storage for authenticating the connection.
