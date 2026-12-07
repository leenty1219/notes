---
title: "connection(_:willSendRequestFor:)"
path: /documentation/foundation/nsurlconnectiondelegate/connection(_:willsendrequestfor:)
url: https://developer.apple.com/documentation/foundation/nsurlconnectiondelegate/connection(_:willsendrequestfor:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# connection(_:willSendRequestFor:)

*Instance Method*

Tells the delegate that the connection will send a request for an authentication challenge.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func connection(_ connection: NSURLConnection, willSendRequestFor challenge: URLAuthenticationChallenge)
```

## Parameters

- `connection`: The connection sending the message.
- `challenge`: The authentication challenge for which a request is being sent.

## Discussion

This method allows the delegate to make an informed decision about connection authentication at once. If the delegate implements this method, it has no need to implement [`connection(_:canAuthenticateAgainstProtectionSpace:)`](connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) or [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md). In fact, those other methods are not invoked (except on older operating systems, where applicable).

In this method,you *must* invoke one of the challenge-responder methods ([`URLAuthenticationChallengeSender`](../urlauthenticationchallengesender.md) protocol):

- [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md)
- [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md)
- [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md)
- [`performDefaultHandling(for:)`](../urlauthenticationchallengesender/performdefaulthandling(for_)~4a9f12.md)
- [`rejectProtectionSpaceAndContinue(with:)`](../urlauthenticationchallengesender/rejectprotectionspaceandcontinue(with_)~d9f1bf.md)

> **Important**
>
>  Your delegate method is called on the thread where the connection is scheduled. Always call the methods above on that same thread.

You might also want to analyze `challenge` for the authentication scheme and the proposed credential before calling a [`URLAuthenticationChallengeSender`](../urlauthenticationchallengesender.md) method. You should never assume that a proposed credential is present. You can either create your own credential and respond with that, or you can send the proposed credential back. (Because this object is immutable, if you want to change it you must copy it and then modify the copy.)

## See Also

### Related Documentation

- [URL Loading System](../url-loading-system.md) — Interact with URLs and communicate with servers using standard Internet protocols.

### Connection Authentication

- [`connection(_:canAuthenticateAgainstProtectionSpace:)`](connection(__canauthenticateagainstprotectionspace_)~0e2d40.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication. *(deprecated)*
- [`connection(_:didCancel:)`](connection(__didcancel_)~195fe7.md) — Sent when a connection cancels an authentication challenge. *(deprecated)*
- [`connection(_:didReceive:)`](connection(__didreceive_)~2ac528.md) — Sent when a connection must authenticate a challenge in order to download its request. *(deprecated)*
- [`connectionShouldUseCredentialStorage(_:)`](connectionshouldusecredentialstorage(__)~a042c4.md) — Sent to determine whether the URL loader should use the credential storage for authenticating the connection.
