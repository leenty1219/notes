---
title: "download(_:didReceive:)"
path: /documentation/foundation/nsurldownloaddelegate/download(_:didreceive:)-1pc0v
url: https://developer.apple.com/documentation/foundation/nsurldownloaddelegate/download(_:didreceive:)-1pc0v
kind: method
module: Foundation
platforms: "macOS 10.2+"
---

# download(_:didReceive:)

*Instance Method*

Sent when the URL download must authenticate a challenge in order to download the request.

**Availability:** macOS 10.2+

```swift
optional func download(_ download: NSURLDownload, didReceive challenge: URLAuthenticationChallenge)
```

## Parameters

- `download`: The URL download object sending the message.
- `challenge`: The URL authentication challenge that must be authenticated in order to download the request.

## Discussion

This method gives the delegate the opportunity to determine the course of action taken for the challenge: provide credentials, continue without providing credentials or cancel the authentication challenge and the download.

The delegate can determine the number of previous authentication challenges by sending the message [`previousFailureCount`](../urlauthenticationchallenge/previousfailurecount.md) to `challenge`.

If the previous failure count is 0 and the value returned by [`proposedCredential`](../urlauthenticationchallenge/proposedcredential.md) is `nil`, the delegate can create a new NSURLCredential object, providing information specific to the type of credential, and send a [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md) message to `[challenge sender]`, passing the credential and `challenge` as parameters. If [`proposedCredential`](../urlauthenticationchallenge/proposedcredential.md) is not `nil`, the value is a credential from the URL or the shared credential storage that can be provided to the user as feedback.

The delegate may decide to abandon further attempts at authentication at any time by sending `[challenge sender]` a [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) or a [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md) message. The specific action is implementation dependent.

If the delegate implements this method, the download will suspend until `[challenge sender]` is sent one of the following messages: [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md), [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) or [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md).

If the delegate does not implement this method the default implementation is used. If a valid credential for the request is provided as part of the URL, or is available from the NSURLCredentialStorage the `[challenge sender]` is sent a [`use(_:for:)`](../urlauthenticationchallengesender/use(__for_)~5fc25a.md) with the credential. If the challenge has no credential or the credentials fail to authorize access, then [`continueWithoutCredential(for:)`](../urlauthenticationchallengesender/continuewithoutcredential(for_)~13c98d.md) is sent to `[challenge sender]` instead.

## See Also

### Download Authentication

- [`download(_:canAuthenticateAgainstProtectionSpace:)`](download(__canauthenticateagainstprotectionspace_)~7ad9c1.md) — Sent to determine whether the delegate is able to respond to a protection space’s form of authentication.
- [`download(_:didCancel:)`](download(__didcancel_)~069c27.md) — Sent if an authentication challenge is canceled due to the protocol implementation encountering an error.
- [`downloadShouldUseCredentialStorage(_:)`](downloadshouldusecredentialstorage(__)~13d5d7.md) — Sent to determine whether the URL loader should consult the credential storage to authenticate the download.
