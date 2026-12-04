---
title: "ASAuthorizationCredential"
path: /documentation/authenticationservices/asauthorizationcredential
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationcredential
kind: protocol
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ASAuthorizationCredential

*Protocol*

An interface that all credentials share.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol ASAuthorizationCredential : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Inherited By

- [`ASAuthorizationPublicKeyCredentialAssertion`](asauthorizationpublickeycredentialassertion.md) — An interface for establishing a public key-based assertion.
- [`ASAuthorizationPublicKeyCredentialRegistration`](asauthorizationpublickeycredentialregistration.md) — An interface that credential registration requests adhere to.
- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.

### Conforming Types

- [`ASAuthorizationAccountCreationPlatformPublicKeyCredential`](asauthorizationaccountcreationplatformpublickeycredential.md)
- [`ASAuthorizationAppleIDCredential`](asauthorizationappleidcredential.md) — A credential that results from a successful Apple ID authentication.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistration`](asauthorizationplatformpublickeycredentialregistration.md) — A newly created platform credential that results from a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.
- [`ASAuthorizationSingleSignOnCredential`](asauthorizationsinglesignoncredential.md) — A credential that results from a successful single sign-on (SSO) authentication.
- [`ASOneTimeCodeCredential`](asonetimecodecredential.md) — A one-time passcode (OTP) credential.
- [`ASPasskeyAssertionCredential`](aspasskeyassertioncredential.md) — A passkey assertion credential.
- [`ASPasskeyRegistrationCredential`](aspasskeyregistrationcredential.md) — A passkey registration credential.
- [`ASPasswordCredential`](aspasswordcredential.md) — A password credential.

## See Also

### Getting the Credential

- [`credential`](asauthorization/credential.md) — Information provided about a user after successful authentication.
