---
title: "ASAuthorizationProviderExtensionAuthenticationMethod"
path: /documentation/authenticationservices/asauthorizationproviderextensionauthenticationmethod
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionauthenticationmethod
kind: enum
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionAuthenticationMethod

*Enumeration*

The platform single sign-on method for the user.

**Availability:** macOS 13.0+

```swift
enum ASAuthorizationProviderExtensionAuthenticationMethod
```

## Topics

### Identifying the methods

- [`ASAuthorizationProviderExtensionAuthenticationMethod.password`](asauthorizationproviderextensionauthenticationmethod/password.md) — Password authentication.
- [`ASAuthorizationProviderExtensionAuthenticationMethod.userSecureEnclaveKey`](asauthorizationproviderextensionauthenticationmethod/usersecureenclavekey.md) — Secure Enclave key authentication.

### Enumeration Cases

- [`ASAuthorizationProviderExtensionAuthenticationMethod.smartCard`](asauthorizationproviderextensionauthenticationmethod/smartcard.md)
- [`ASAuthorizationProviderExtensionAuthenticationMethod.openID`](asauthorizationproviderextensionauthenticationmethod/openid.md)

### Initializers

- [`init(rawValue:)`](asauthorizationproviderextensionauthenticationmethod/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Essentials

- [Creating extensions that support Platform SSO](creating-extensions-that-support-platform-sso.md) — Configure capabilities and authentication options for extensions.
- [Registering devices and users](registering-devices-and-users.md) — Implement device and user registration.
- [`ASAuthorizationProviderExtensionRegistrationHandler`](asauthorizationproviderextensionregistrationhandler.md) — An interface through which a single sign-on (SSO) authentication provider extension registers users and devices for platform SSO.
- [`ASAuthorizationProviderExtensionRequestOptions`](asauthorizationproviderextensionrequestoptions.md) — The options for the extension to obtain the status of the registration.
- [`ASAuthorizationProviderExtensionRegistrationResult`](asauthorizationproviderextensionregistrationresult.md) — The registration result.
