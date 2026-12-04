---
title: "beginDeviceRegistration(loginManager:options:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/begindeviceregistration(loginmanager:options:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/begindeviceregistration(loginmanager:options:completion:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# beginDeviceRegistration(loginManager:options:completion:)

*Instance Method*

Initiates the device registration process for the single sign-on extension.

**Availability:** macOS 13.0+

```swift
func beginDeviceRegistration(loginManager: ASAuthorizationProviderExtensionLoginManager, options: ASAuthorizationProviderExtensionRequestOptions = [], completion: @escaping @Sendable (ASAuthorizationProviderExtensionRegistrationResult) -> Void)
```
*Platforms: macOS*

```swift
func beginDeviceRegistration(loginManager: ASAuthorizationProviderExtensionLoginManager, options: ASAuthorizationProviderExtensionRequestOptions = []) async -> ASAuthorizationProviderExtensionRegistrationResult
```
*Platforms: macOS*

## Parameters

- `loginManager`: The login manager for interfacing with platform SSO.
- `options`: The request options that apply to the request.
- `completion`: The completion to call to continue device registration.

## Mentioned in

- [Registering devices and users](../registering-devices-and-users.md)

## Discussion

The completion handler returns the status as an [`ASAuthorizationProviderExtensionRegistrationResult`](../asauthorizationproviderextensionregistrationresult.md).

## See Also

### Registering users and devices

- [`beginUserRegistration(loginManager:userName:method:options:completion:)`](beginuserregistration(loginmanager_username_method_options_completion_)~c73d80.md) — Initiates the user registration process for the user and the single sign-on extension.
- [`registrationDidComplete()`](registrationdidcomplete().md) — Calls the extension to allow it to complete registration.
