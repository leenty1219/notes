---
title: "ASAuthorizationPublicKeyCredentialRegistration"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialregistration
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialregistration
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialRegistration

*Protocol*

An interface that credential registration requests adhere to.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
protocol ASAuthorizationPublicKeyCredentialRegistration : ASPublicKeyCredential
```

## Topics

### Getting attestation information

- [`rawAttestationObject`](asauthorizationpublickeycredentialregistration/rawattestationobject.md) — A data object that contains the returned attestation.

## Relationships

### Inherits From

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialRegistration`](asauthorizationplatformpublickeycredentialregistration.md) — A newly created platform credential that results from a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.

## See Also

### Account registration

- [`ASAuthorizationPlatformPublicKeyCredentialRegistration`](asauthorizationplatformpublickeycredentialregistration.md) — A newly created platform credential that results from a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.
- [`ASAuthorizationPublicKeyCredentialRegistrationRequest`](asauthorizationpublickeycredentialregistrationrequest.md) — An interface that defines properties for a credential registration request.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistrationRequest`](asauthorizationplatformpublickeycredentialregistrationrequest.md) — The object for registering a new platform public key credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistrationRequest`](asauthorizationsecuritykeypublickeycredentialregistrationrequest.md) — The object for registering a new security key credential.
