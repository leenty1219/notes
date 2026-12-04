---
title: "credentialWithIdentity:certificates:persistence:"
path: /documentation/foundation/nsurlcredential/credentialwithidentity:certificates:persistence:
url: https://developer.apple.com/documentation/foundation/nsurlcredential/credentialwithidentity:certificates:persistence:
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# credentialWithIdentity:certificates:persistence:

*Type Method*

Creates a URL credential instance for resolving a client certificate authentication challenge.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSURLCredential *) credentialWithIdentity:(SecIdentityRef) identity certificates:(NSArray *) certArray persistence:(NSURLCredentialPersistence) persistence;
```

## Parameters

- `identity`: The identity for the credential.
- `certArray`: An array of one or more `SecCertificateRef` objects representing intermediate certificates leading from the identity’s certificate to a trusted root, or `nil` if the server does not need any intermediate certificates to authenticate the client.
- `persistence`: The method ignores this parameter; you should supply a value of [`URLCredential.Persistence.forSession`](../urlcredential/persistence-swift.enum/forsession.md) because that most accurately reflects the actual behaviour.

## Return Value

A new URL credential object, using the provided identity and, optionally, an array of intermediate certificates.

## Discussion

When you receive a client certificate authentication challenge ([`NSURLAuthenticationMethodClientCertificate`](../nsurlauthenticationmethodclientcertificate.md)) and want to resolve it successfully, you must supply a credential created using this method.

In most cases you should pass `nil` to the `certArray` parameter. You only need to supply an array of intermediate certificates if the server needs those intermediate certificates to authenticate the client. Typically this isn’t necessary because the server already has a copy of the relevant intermediate certificates.

## See Also

### Creating a credential

- [`credentialWithUser:password:persistence:`](credentialwithuser_password_persistence_~741588.md) — Creates a URL credential instance for internet password authentication with a given user name and password, using a given persistence setting.
- [`init(identity:certificates:persistence:)`](../urlcredential/init(identity_certificates_persistence_)~de218a.md) — Creates a URL credential instance for resolving a client certificate authentication challenge.
- [`init(trust:)`](../urlcredential/init(trust_)~6a3ebc.md) — Creates a URL credential instance for server trust authentication, initialized with a accepted trust.
- [`init(user:password:persistence:)`](../urlcredential/init(user_password_persistence_)~6a51e6.md) — Creates a URL credential instance initialized with a given user name and password, using a given persistence setting.
- [`URLCredential.Persistence`](../urlcredential/persistence-swift.enum.md) — Constants that specify how long the credential will be kept.
