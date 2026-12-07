---
title: "ASAuthorizationPublicKeyCredentialAttestationKind"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialattestationkind
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialattestationkind
kind: struct
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialAttestationKind

*Structure*

A structure that defines the types of attestations a developer can request.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
struct ASAuthorizationPublicKeyCredentialAttestationKind
```

## Topics

### Creating the attestation type

- [`init(_:)`](asauthorizationpublickeycredentialattestationkind/init(__)~00a2b9.md) — Creates the object with an attestation type.
- [`init(rawValue:)`](asauthorizationpublickeycredentialattestationkind/init(rawvalue_)~856649.md) — Creates the object with an attestation type.

### Getting attestation types

- [`none`](asauthorizationpublickeycredentialattestationkind/none.md) — An attestation kind of none.
- [`direct`](asauthorizationpublickeycredentialattestationkind/direct.md) — An attestation kind of direct.
- [`enterprise`](asauthorizationpublickeycredentialattestationkind/enterprise.md) — An attestation kind of enterprise.
- [`indirect`](asauthorizationpublickeycredentialattestationkind/indirect.md) — An attestation kind of indirect.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Request configuration

- [`ASPublicKeyCredential`](aspublickeycredential.md) — An interface that defines the properties of the public key.
- [`ASAuthorizationPublicKeyCredentialParameters`](asauthorizationpublickeycredentialparameters.md) — An object that provides required parameters for the credential during registration.
- [`ASCOSEAlgorithmIdentifier`](ascosealgorithmidentifier.md) — An identifier for the algorithm that a credential’s key pair uses.
- [`ASCOSEEllipticCurveIdentifier`](ascoseellipticcurveidentifier.md) — A structure that contains the elliptic curve identifier.
- [`ASAuthorizationPublicKeyCredentialResidentKeyPreference`](asauthorizationpublickeycredentialresidentkeypreference.md) — A structure that specifies the relying party’s preference for resident key storage.
- [`ASAuthorizationPublicKeyCredentialUserVerificationPreference`](asauthorizationpublickeycredentialuserverificationpreference.md) — A structure that defines the relying party’s user verification preference.
- [`ASAuthorizationPublicKeyCredentialDescriptor`](asauthorizationpublickeycredentialdescriptor.md) — An interface that defines the credential identifier.
- [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) — An object that holds the credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor`](asauthorizationsecuritykeypublickeycredentialdescriptor.md) — An object that holds public key credential transport information.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport.md) — A structure that defines the security key credential transport type.
- [`allSupported`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport/allsupported.md) — An array of currently supported transport types.
