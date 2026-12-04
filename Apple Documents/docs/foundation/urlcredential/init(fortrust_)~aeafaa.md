---
title: "init(forTrust:)"
path: /documentation/foundation/urlcredential/init(fortrust:)
url: https://developer.apple.com/documentation/foundation/urlcredential/init(fortrust:)
kind: init
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(forTrust:)

*Initializer*

Creates a URL credential instance for server trust authentication with a given accepted trust.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(forTrust trust: SecTrust)
```

## Parameters

- `trust`: The accepted trust.

## Return Value

A new URL credential object, containing the accepted server trust.

## Discussion

Before creating a server trust credential, it is the responsibility of the delegate of an [`NSURLConnection`](../nsurlconnection.md) instance or an [`NSURLDownload`](../nsurldownload.md) instance to evaluate the trust. Do this by calling [`SecTrustEvaluate(_:_:)`](../../security/sectrustevaluate(____)~943340.md), passing it the trust obtained from the `serverTrust` method of the server’s [`URLProtectionSpace`](../urlprotectionspace.md) instance. If the trust is invalid, the authentication challenge should be cancelled with [`cancel(_:)`](../urlauthenticationchallengesender/cancel(__)~b0fffa.md).

## See Also

### Creating a credential

- [`init(identity:certificates:persistence:)`](init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(trust:)`](init(trust_)~6a3ebc.md) — Creates a URL credential instance for server trust authentication, initialized with a accepted trust.
- [`init(user:password:persistence:)`](init(user_password_persistence_)~6a51e6.md) — Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.
- [`URLCredential.Persistence`](persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
