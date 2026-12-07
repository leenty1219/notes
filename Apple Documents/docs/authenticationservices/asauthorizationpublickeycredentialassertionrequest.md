---
title: "ASAuthorizationPublicKeyCredentialAssertionRequest"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertionrequest
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialAssertionRequest

*Protocol*

An interface for requesting a public key-based credential assertion.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
protocol ASAuthorizationPublicKeyCredentialAssertionRequest : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Topics

### Getting the properties

- [`challenge`](asauthorizationpublickeycredentialassertionrequest/challenge.md) — The challenge to sign.
- [`relyingPartyIdentifier`](asauthorizationpublickeycredentialassertionrequest/relyingpartyidentifier.md) — The domain name of the website for the credential.
- [`allowedCredentials`](asauthorizationpublickeycredentialassertionrequest/allowedcredentials.md) — A list of allowed credential descriptors the user attempts to sign in with.
- [`userVerificationPreference`](asauthorizationpublickeycredentialassertionrequest/userverificationpreference.md) — A preference that indicates whether the authenticator attempts to verify the user at the time of sign-in.

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationsecuritykeypublickeycredentialassertionrequest.md) — A class that defines the assertion request type for security key credentials.

## See Also

### Account authentication

- [`ASAuthorizationPublicKeyCredentialAssertion`](asauthorizationpublickeycredentialassertion.md) — An interface for establishing a public key-based assertion.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationsecuritykeypublickeycredentialassertionrequest.md) — A class that defines the assertion request type for security key credentials.
