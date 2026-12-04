---
title: "ASAuthorizationPublicKeyCredentialResidentKeyPreference"
path: /documentation/authenticationservices/asauthorizationpublickeycredentialresidentkeypreference
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationpublickeycredentialresidentkeypreference
kind: struct
module: Authentication Services
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# ASAuthorizationPublicKeyCredentialResidentKeyPreference

*Structure*

A structure that specifies the relying party’s preference for resident key storage.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
struct ASAuthorizationPublicKeyCredentialResidentKeyPreference
```

## Topics

### Creating the preference

- [`init(_:)`](asauthorizationpublickeycredentialresidentkeypreference/init(__)~00a2b9.md) — Creates the object with a preference.
- [`init(rawValue:)`](asauthorizationpublickeycredentialresidentkeypreference/init(rawvalue_)~856649.md) — Creates the object with a preference.

### Getting preferences

- [`discouraged`](asauthorizationpublickeycredentialresidentkeypreference/discouraged.md) — The preference for the device not to store the resident key.
- [`preferred`](asauthorizationpublickeycredentialresidentkeypreference/preferred.md) — The preference for the device to store the resident key.
- [`required`](asauthorizationpublickeycredentialresidentkeypreference/required.md) — The device must store the resident key.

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
- [`ASAuthorizationPublicKeyCredentialAttestationKind`](asauthorizationpublickeycredentialattestationkind.md) — A structure that defines the types of attestations a developer can request.
- [`ASAuthorizationPublicKeyCredentialUserVerificationPreference`](asauthorizationpublickeycredentialuserverificationpreference.md) — A structure that defines the relying party’s user verification preference.
- [`ASAuthorizationPublicKeyCredentialDescriptor`](asauthorizationpublickeycredentialdescriptor.md) — An interface that defines the credential identifier.
- [`ASAuthorizationPlatformPublicKeyCredentialDescriptor`](asauthorizationplatformpublickeycredentialdescriptor.md) — An object that holds the credential.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor`](asauthorizationsecuritykeypublickeycredentialdescriptor.md) — An object that holds public key credential transport information.
- [`ASAuthorizationSecurityKeyPublicKeyCredentialDescriptor.Transport`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport.md) — A structure that defines the security key credential transport type.
- [`allSupported`](asauthorizationsecuritykeypublickeycredentialdescriptor/transport/allsupported.md) — An array of currently supported transport types.
