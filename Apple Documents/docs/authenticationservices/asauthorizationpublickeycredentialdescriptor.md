---
title: "ASAuthorizationPublicKeyCredentialDescriptor"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialdescriptor
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialdescriptor
kind: protocol
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialDescriptor

*Protocol*

An interface that defines the credential identifier.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+

```swift
protocol ASAuthorizationPublicKeyCredentialDescriptor : NSCopying, NSSecureCoding, NSObjectProtocol
```

## Topics

### Getting the credential

- [`credentialID`](asauthorizationpublickeycredentialdescriptor/credentialid.md) — An identifier the authenticator generates during registration to uniquely identify a specific credential.

## Relationships

### Inherits From

- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

### Conforming Types

- [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) — An object that holds the credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor`](asauthorizationsecuritykeypublickeycredentialdescriptor.md) — An object that holds public key credential transport information.

## See Also

### Request configuration

- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.
- [`ASAuthorizationPublicKeyCredentialParameters`](asauthorizationpublickeycredentialparameters.md) — An object that provides required parameters for the credential during registration.
- [`ASCOSEAlgorithmIdentifier`](ascosealgorithmidentifier.md) — An identifier for the algorithm that a credential’s key pair uses.
- [`ASCOSEEllipticCurveIdentifier`](ascoseellipticcurveidentifier.md) — A structure that contains the elliptic curve identifier.
- [`ASAuthorizationPublicKeyCredentialAttestationKind`](asauthorizationpublickeycredentialattestationkind.md) — A structure that defines the types of attestations a developer can request.
- [`ASAuthorizationPublicKeyCredentialResidentKeyPreference`](asauthorizationpublickeycredentialresidentkeypreference.md) — A structure that specifies the relying party’s preference for resident key storage.
- [`ASAuthorizationPublicKeyCredentialUserVerificationPreference`](asauthorizationpublickeycredentialuserverificationpreference.md) — A structure that defines the relying party’s user verification preference.
- [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) — An object that holds the credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor`](asauthorizationsecuritykeypublickeycredentialdescriptor.md) — An object that holds public key credential transport information.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport.md) — A structure that defines the security key credential transport type.
- [`allSupported`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport/allsupported.md) — An array of currently supported transport types.
