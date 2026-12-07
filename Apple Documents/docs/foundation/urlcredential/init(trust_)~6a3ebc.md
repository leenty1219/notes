---
title: "init(trust:)"
path: /documentation/foundation/urlcredential/init(trust:)
url: https://developer.apple.com/documentation/foundation/urlcredential/init(trust:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(trust:)

*Initializer*

Creates a URL credential instance for server trust authentication, initialized with a accepted trust.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(trust: SecTrust)
```

## Parameters

- `trust`: The accepted trust.

## Return Value

A new URL credential object, containing the provided server trust.

## Discussion

Before your implementation of [`urlSession(_:task:didReceive:completionHandler:)`](../urlsessiontaskdelegate/urlsession(__task_didreceive_completionhandler_)~864868.md) uses this initializer to create a server trust credential, you are responsible for evaluating the received [`SecTrust`](../../security/sectrust.md) instance. You get this [`serverTrust`](../urlprotectionspace/servertrust.md) from the [`protectionSpace`](../urlauthenticationchallenge/protectionspace.md) of the [`URLAuthenticationChallenge`](../urlauthenticationchallenge.md) parameter that is passed to your delegate method. Pass the trust instance to [`SecTrustEvaluate(_:_:)`](../../security/sectrustevaluate(____)~943340.md) to evaluate it. If this call indicates the trust is invalid, you should cancel the challenge by passing the [`URLSession.AuthChallengeDisposition.cancelAuthenticationChallenge`](../urlsession/authchallengedisposition/cancelauthenticationchallenge.md) disposition to the completion handler.

## See Also

### Creating a credential

- [`init(forTrust:)`](init(fortrust_)~aeafaa.md) — Creates a URL credential instance for server trust authentication with a given accepted trust.
- [`init(identity:certificates:persistence:)`](init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(user:password:persistence:)`](init(user_password_persistence_)~6a51e6.md) — Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
