---
title: "ASAuthorizationPublicKeyCredentialAssertion"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialassertion
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialassertion
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialAssertion

*Protocol*

An interface for establishing a public key-based assertion.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
protocol ASAuthorizationPublicKeyCredentialAssertion : ASPublicKeyCredential
```

## Overview

Both [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) and [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) adhere to this interface.

## Topics

### Getting the properties

- [`signature`](asauthorizationpublickeycredentialassertion/signature.md) — The signature for the assertion.
- [`userID`](asauthorizationpublickeycredentialassertion/userid.md) — A user identifier for the assertion.
- [`rawAuthenticatorData`](asauthorizationpublickeycredentialassertion/rawauthenticatordata.md) — A byte sequence that contains additional information about the credential.

## Relationships

### Inherits From

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.

## See Also

### Account authentication

- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.
- [`ASAuthorizationPublicKeyCredentialAssertionRequest`](asauthorizationpublickeycredentialassertionrequest.md) — An interface for requesting a public key-based credential assertion.
- [`ASAuthorizationPlatformPublicKeyCredentialAssertionRequest`](asauthorizationplatformpublickeycredentialassertionrequest.md) — The concrete assertion request type for platform credentials.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertionRequest`](asauthorizationsecuritykeypublickeycredentialassertionrequest.md) — A class that defines the assertion request type for security key credentials.
