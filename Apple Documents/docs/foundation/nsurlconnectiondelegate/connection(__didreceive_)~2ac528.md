---
title: "connection(_:didReceive:)"
path: /documentation/foundation/nsurlconnectiondelegate/connection(_:didreceive:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate/connection(_:didreceive:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# connection(_:didReceive:)

*Instance Method*

Sent when a connection must authenticate a challenge in order to download its request.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.2+ (deprecated 10.10), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
optional func connection(_ connection: NSURLConnection, didReceive challenge: URLAuthenticationChallenge)
```

## Parameters

- `connection`: The connection sending the message.
- `challenge`: The challenge that `connection` must authenticate in order to download its request.

## Discussion

This method gives the delegate the opportunity to determine the course of action taken for the challenge: provide credentials, continue without providing credentials, or cancel the authentication challenge and the download.

> **Note**
>
>  This method is not called if the delegate implements the [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) method.

The delegate can determine the number of previous authentication challenges by sending the message [`previousFailureCount`](../urlauthenticationchallenge/previousfailurecount.md) to `challenge`.

If the previous failure count is 0 and the value returned by [`proposedCredential`](../urlauthenticationchallenge/proposedcredential.md) is `nil`, the delegate can create a new NSURLCredential object, providing information specific to the type of credential, and send a [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md) message to `[challenge sender]`, passing the credential and `challenge` as parameters. If [`proposedCredential`](../urlauthenticationchallenge/proposedcredential.md) is not `nil`, the value is a credential from the URL or the shared credential storage that can be provided to the user as feedback.

The delegate may decide to abandon further attempts at authentication at any time by sending `[challenge sender]` a [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) or a [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md) message. The specific action is implementation dependent.

If the delegate implements this method, the download will suspend until `[challenge sender]` is sent one of the following messages: [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md), [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) or [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md).

If the delegate does not implement this method the default implementation is used. If a valid credential for the request is provided as part of the URL, or is available from the NSURLCredentialStorage the `[challenge sender]` is sent a [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md) with the credential. If the challenge has no credential or the credentials fail to authorize access, then [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) is sent to `[challenge sender]` instead.

## See Also

### Related Documentation

- [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md) — Attempt to use a given credential for a given authentication challenge.
- [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) — Attempt to continue downloading a request without providing a credential for a given challenge.
- [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md) — Cancels a given authentication challenge.

### Connection Authentication

- [`connection(_:willSendRequestFor:)`](connection(__willsendrequestfor_)~63dba3.md) — Tells the delegate that the connection will send a request for an authentication challenge.
- [`connection(_:canAuthenticateAgainstProtectionSpace:)`](connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication. *(deprecated)*
- [`connection(_:didCancel:)`](connection(__didcancel_)~195fe7.md) — Sent when a connection cancels an authentication challenge. *(deprecated)*
- [`connectionShouldUseCredentialStorage(_:)`](connectionshouldusecredentialstorage(__)~a042c4.md) — Sent to determine whether the URL loader should use the credential storage for authenticating the connection.
