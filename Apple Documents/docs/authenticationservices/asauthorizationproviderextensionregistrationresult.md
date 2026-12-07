---
title: "ASAuthorizationProviderExtensionRegistrationResult"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationresult
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationresult
kind: enum
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionRegistrationResult

*Enumeration*

The registration result.

**Availability:** macOS 13.0+

```swift
enum ASAuthorizationProviderExtensionRegistrationResult
```

## Mentioned in

- [Registering devices and users](registering-devices-and-users.md)

## Topics

### Identifying the results

- [`ASAuthorizationProviderExtensionRegistrationResult.failed`](asauthorizationproviderextensionregistrationresult/failed.md) — The registration fails to complete and the system retries later.
- [`ASAuthorizationProviderExtensionRegistrationResult.failedNoRetry`](asauthorizationproviderextensionregistrationresult/failednoretry.md) — The registration fails to complete and the system doesn’t retry later.
- [`ASAuthorizationProviderExtensionRegistrationResult.success`](asauthorizationproviderextensionregistrationresult/success.md) — The registration succeeds.
- [`ASAuthorizationProviderExtensionRegistrationResult.userInterfaceRequired`](asauthorizationproviderextensionregistrationresult/userinterfacerequired.md) — The user interface is required to complete registration.

### Initializers

- [`init(rawValue:)`](asauthorizationproviderextensionregistrationresult/init(rawvalue_)~856649.md)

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
- [`ASAuthorizationProviderExtensionAuthenticationMethod`](asauthorizationproviderextensionauthenticationmethod.md) — The platform single sign-on method for the user.
- [`ASAuthorizationProviderExtensionRequestOptions`](asauthorizationproviderextensionrequestoptions.md) — The options for the extension to obtain the status of the registration.
