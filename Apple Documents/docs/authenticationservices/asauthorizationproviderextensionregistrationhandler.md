---
title: "ASAuthorizationProviderExtensionRegistrationHandler"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler
kind: protocol
module: Authentication Services
platforms: "macOS 13.0+"
---

# ASAuthorizationProviderExtensionRegistrationHandler

*Protocol*

An interface through which a single sign-on (SSO) authentication provider extension registers users and devices for platform SSO.

**Availability:** macOS 13.0+

```swift
protocol ASAuthorizationProviderExtensionRegistrationHandler : NSObjectProtocol
```

## Mentioned in

- [Registering devices and users](registering-devices-and-users.md)

## Topics

### Registering users and devices

- [`beginDeviceRegistration(loginManager:options:completion:)`](asauthorizationproviderextensionregistrationhandler/begindeviceregistration(loginmanager_options_completion_)~ae8260.md) — Initiates the device registration process for the single sign-on extension.
- [`beginUserRegistration(loginManager:userName:method:options:completion:)`](asauthorizationproviderextensionregistrationhandler/beginuserregistration(loginmanager_username_method_options_completion_)~c73d80.md) — Initiates the user registration process for the user and the single sign-on extension.
- [`registrationDidComplete()`](asauthorizationproviderextensionregistrationhandler/registrationdidcomplete().md) — Calls the extension to allow it to complete registration.

### Instance Methods

- [`protocolVersion()`](asauthorizationproviderextensionregistrationhandler/protocolversion().md)
- [`registrationDidCancel()`](asauthorizationproviderextensionregistrationhandler/registrationdidcancel().md)
- [`supportedGrantTypes()`](asauthorizationproviderextensionregistrationhandler/supportedgranttypes().md)
- [`displayNames(forGroups:using:completion:)`](asauthorizationproviderextensionregistrationhandler/displaynames(forgroups_using_completion_)~361550.md)
- [`keyWillRotate(for:newKey:loginManager:completion:)`](asauthorizationproviderextensionregistrationhandler/keywillrotate(for_newkey_loginmanager_completion_)~d9b4ff.md)
- [`profilePictureForUser(using:completion:)`](asauthorizationproviderextensionregistrationhandler/profilepictureforuser(using_completion_)~b70fbf.md)

### Instance Properties

- [`supportedDeviceEncryptionAlgorithms`](asauthorizationproviderextensionregistrationhandler/supporteddeviceencryptionalgorithms.md)
- [`supportedDeviceSigningAlgorithms`](asauthorizationproviderextensionregistrationhandler/supporteddevicesigningalgorithms.md)
- [`supportedUserSecureEnclaveKeySigningAlgorithms`](asauthorizationproviderextensionregistrationhandler/supportedusersecureenclavekeysigningalgorithms.md)

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Essentials

- [Creating extensions that support Platform SSO](creating-extensions-that-support-platform-sso.md) — Configure capabilities and authentication options for extensions.
- [Registering devices and users](registering-devices-and-users.md) — Implement device and user registration.
- [`ASAuthorizationProviderExtensionAuthenticationMethod`](asauthorizationproviderextensionauthenticationmethod.md) — The platform single sign-on method for the user.
- [`ASAuthorizationProviderExtensionRequestOptions`](asauthorizationproviderextensionrequestoptions.md) — The options for the extension to obtain the status of the registration.
- [`ASAuthorizationProviderExtensionRegistrationResult`](asauthorizationproviderextensionregistrationresult.md) — The registration result.
