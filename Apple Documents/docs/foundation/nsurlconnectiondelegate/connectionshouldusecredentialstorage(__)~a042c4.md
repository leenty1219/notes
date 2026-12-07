---
title: "connectionShouldUseCredentialStorage(_:)"
path: /documentation/foundation/nsurlconnectiondelegate/connectionshouldusecredentialstorage(_:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate/connectionshouldusecredentialstorage(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connectionShouldUseCredentialStorage(_:)

*Instance Method*

Sent to determine whether the URL loader should use the credential storage for authenticating the connection.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func connectionShouldUseCredentialStorage(_ connection: NSURLConnection) -> Bool
```

## Parameters

- `connection`: The connection sending the message.

## Discussion

This method is called before any attempt to authenticate is made.

If you return [`false`](../../swift/false.md), the connection does not consult the credential storage automatically, and does not store credentials. However, in your connection:didReceiveAuthenticationChallenge: method, you can consult the credential storage yourself and store credentials yourself, as needed.

Not implementing this method is the same as returning [`true`](../../swift/true.md).

> **Important**
>
>  Prior to iOS 7 and OS X v10.9, the `connectionShouldUseCredentialStorage:` method is never called on delegates that implement the [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) method.
>
> In later operating systems, if the delegate implements the [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) method, the `connectionShouldUseCredentialStorage:` method is called *only* if the app’s deployment target is at least iOS 7 or OS X v10.9.

## See Also

### Connection Authentication

- [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) — Tells the delegate that the connection will send a request for an authentication challenge.
- [`connection(_:canAuthenticateAgainstProtectionSpace:)`](connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication. *(deprecated)*
- [`connection(_:didCancel:)`](connection(__didcancel_)~195fe7.md) — Sent when a connection cancels an authentication challenge. *(deprecated)*
- [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md) — Sent when a connection must authenticate a challenge in order to download its request. *(deprecated)*
