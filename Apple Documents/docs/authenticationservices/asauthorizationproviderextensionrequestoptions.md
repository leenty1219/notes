---
title: "ASAuthorizationProviderExtensionRequestOptions"
path: /documentation/authenticationservices/asauthorizationproviderextensionrequestoptions
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionrequestoptions
kind: struct
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionRequestOptions

*Structure*

The options for the extension to obtain the status of the registration.

**Availability:** macOS 13.0+

```swift
struct ASAuthorizationProviderExtensionRequestOptions
```

## Topics

### Creating the options

- [`init(rawValue:)`](asauthorizationproviderextensionrequestoptions/init(rawvalue_)~856649.md) — Creates the request options.

### Identifying the options

- [`registrationRepair`](asauthorizationproviderextensionrequestoptions/registrationrepair.md) — Indicates that the registration is undergoing repair.
- [`userInteractionEnabled`](asauthorizationproviderextensionrequestoptions/userinteractionenabled.md) — Indicates that the user interface is in an enabled state.

### Type Properties

- [`registrationDeviceKeyMigration`](asauthorizationproviderextensionrequestoptions/registrationdevicekeymigration.md)
- [`registrationSharedDeviceKeys`](asauthorizationproviderextensionrequestoptions/registrationshareddevicekeys.md)
- [`userKeyInvalid`](asauthorizationproviderextensionrequestoptions/userkeyinvalid.md)
- [`setupAssistant`](asauthorizationproviderextensionrequestoptions/setupassistant.md)
- [`strongerKeyAvailable`](asauthorizationproviderextensionrequestoptions/strongerkeyavailable.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Essentials

- [Creating extensions that support Platform SSO](creating-extensions-that-support-platform-sso.md) — Configure capabilities and authentication options for extensions.
- [Registering devices and users](registering-devices-and-users.md) — Implement device and user registration.
- [`ASAuthorizationProviderExtensionRegistrationHandler`](asauthorizationproviderextensionregistrationhandler.md) — An interface through which a single sign-on (SSO) authentication provider extension registers users and devices for platform SSO.
- [`ASAuthorizationProviderExtensionAuthenticationMethod`](asauthorizationproviderextensionauthenticationmethod.md) — The platform single sign-on method for the user.
- [`ASAuthorizationProviderExtensionRegistrationResult`](asauthorizationproviderextensionregistrationresult.md) — The registration result.
