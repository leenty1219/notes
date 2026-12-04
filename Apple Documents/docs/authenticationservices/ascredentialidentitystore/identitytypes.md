---
title: "ASCredentialIdentityStore.IdentityTypes"
path: /documentation/authenticationservices/ascredentialidentitystore/identitytypes
url: https://developer.apple.com/documentation/authenticationservices/ascredentialidentitystore/identitytypes
kind: struct
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+"
---

# ASCredentialIdentityStore.IdentityTypes

*Structure*

The defined identity types for use in retrieving credentials.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, visionOS 1.1+

```swift
struct IdentityTypes
```

## Topics

### Working with identity types

- [`passkey`](identitytypes/passkey.md) — The passkey identity type.
- [`password`](identitytypes/password.md) — The password identity type.
- [`oneTimeCode`](identitytypes/onetimecode.md) — The one-time code identity type.

### Working with raw values

- [`init(rawValue:)`](identitytypes/init(rawvalue_)~856649.md) — Creates an instance with the specified raw value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Enumerations

- [`ASAuthorizationProviderExtensionLoginConfiguration.FederationType`](../asauthorizationproviderextensionloginconfiguration/federationtype-swift.enum.md)
- [`ASAuthorizationProviderExtensionLoginConfiguration.UserSecureEnclaveKeyBiometricPolicy`](../asauthorizationproviderextensionloginconfiguration/usersecureenclavekeybiometricpolicy-swift.struct.md)
- [`ASAuthorizationProviderExtensionPlatformSSOProtocolVersion`](../asauthorizationproviderextensionplatformssoprotocolversion.md)
- [`ASAuthorizationProviderExtensionSupportedGrantTypes`](../asauthorizationproviderextensionsupportedgranttypes.md)
- [`ASAuthorizationPublicKeyCredentialAttachment`](../asauthorizationpublickeycredentialattachment.md)
- [`ASPublicKeyCredentialClientDataCrossOriginValue`](../aspublickeycredentialclientdatacrossoriginvalue.md)
- [`ASUserAgeRange`](../asuseragerange.md)
