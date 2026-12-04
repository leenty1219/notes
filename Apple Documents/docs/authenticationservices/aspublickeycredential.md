---
title: "ASPublicKeyCredential"
path: /documentation/authenticationservices/aspublickeycredential
url: https://developer.apple.com/documentation/authenticationservices/aspublickeycredential
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# ASPublicKeyCredential

*Protocol*

An interface that defines the properties of the public key.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
protocol ASPublicKeyCredential : ASAuthorizationCredential
```

## Topics

### Getting the properties

- [`credentialID`](aspublickeycredential/credentialid.md) — An identifier that the authenticator generates during registration to uniquely identify a specific credential.
- [`rawClientDataJSON`](aspublickeycredential/rawclientdatajson.md) — Raw data that contains a JSON-compatible encoding of the client data.

## Relationships

### Inherits From

- [`ASAuthorizationCredential`](asauthorizationcredential.md) — An interface that all credentials share.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Inherited By

- [`ASAuthorizationPublicKeyCredentialAssertion`](asauthorizationpublickeycredentialassertion.md) — An interface for establishing a public key-based assertion.
- [`ASAuthorizationPublicKeyCredentialRegistration`](asauthorizationpublickeycredentialregistration.md) — An interface that credential registration requests adhere to.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialAssertion`](asauthorizationplatformpublickeycredentialassertion.md) — A class that represents the platform credential assertion type.
- [`ASAuthorizationPlatformPublicKeyCredentialRegistration`](asauthorizationplatformpublickeycredentialregistration.md) — A newly created platform credential that results from a credential registration request.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialAssertion`](asauthorizationsecuritykeypublickeycredentialassertion.md) — A class that represents the security key credential assertion type.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialRegistration`](asauthorizationsecuritykeypublickeycredentialregistration.md) — A newly created security key credential that results from a credential registration request.

## See Also

### Request configuration

- [`ASAuthorizationPublicKeyCredentialParameters`](asauthorizationpublickeycredentialparameters.md) — An object that provides required parameters for the credential during registration.
- [`ASCOSEAlgorithmIdentifier`](ascosealgorithmidentifier.md) — An identifier for the algorithm that a credential’s key pair uses.
- [`ASCOSEEllipticCurveIdentifier`](ascoseellipticcurveidentifier.md) — A structure that contains the elliptic curve identifier.
- [`ASAuthorizationPublicKeyCredentialAttestationKind`](asauthorizationpublickeycredentialattestationkind.md) — A structure that defines the types of attestations a developer can request.
- [`ASAuthorizationPublicKeyCredentialResidentKeyPreference`](asauthorizationpublickeycredentialresidentkeypreference.md) — A structure that specifies the relying party’s preference for resident key storage.
- [`ASAuthorizationPublicKeyCredentialUserVerificationPreference`](asauthorizationpublickeycredentialuserverificationpreference.md) — A structure that defines the relying party’s user verification preference.
- [`ASAuthorizationPublicKeyCredentialDescriptor`](asauthorizationpublickeycredentialdescriptor.md) — An interface that defines the credential identifier.
- [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) — An object that holds the credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor`](asauthorizationsecuritykeypublickeycredentialdescriptor.md) — An object that holds public key credential transport information.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport.md) — A structure that defines the security key credential transport type.
- [`allSupported`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport/allsupported.md) — An array of currently supported transport types.
