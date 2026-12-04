---
title: "beginUserRegistration(loginManager:userName:method:options:completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/beginuserregistration(loginmanager:username:method:options:completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/beginuserregistration(loginmanager:username:method:options:completion:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# beginUserRegistration(loginManager:userName:method:options:completion:)

*Instance Method*

Initiates the user registration process for the user and the single sign-on extension.

**Availability:** macOS 13.0+

```swift
func beginUserRegistration(loginManager: ASAuthorizationProviderExtensionLoginManager, userName: String?, method authenticationMethod: ASAuthorizationProviderExtensionAuthenticationMethod, options: ASAuthorizationProviderExtensionRequestOptions = [], completion: @escaping @Sendable (ASAuthorizationProviderExtensionRegistrationResult) -> Void)
```
*Platforms: macOS*

```swift
func beginUserRegistration(loginManager: ASAuthorizationProviderExtensionLoginManager, userName: String?, method authenticationMethod: ASAuthorizationProviderExtensionAuthenticationMethod, options: ASAuthorizationProviderExtensionRequestOptions = []) async -> ASAuthorizationProviderExtensionRegistrationResult
```
*Platforms: macOS*

## Parameters

- `loginManager`: The login manager for interfacing with platform SSO.
- `userName`: The user name for the user registration.
- `authenticationMethod`: The authentication method to use for the user.
- `options`: The request options that apply to the request.
- `completion`: The completion to call to continue user registration.

## Mentioned in

- [Registering devices and users](../registering-devices-and-users.md)

## Discussion

The completion handler returns the status as an [`ASAuthorizationProviderExtensionRegistrationResult`](../asauthorizationproviderextensionregistrationresult.md).

## See Also

### Registering users and devices

- [`beginDeviceRegistration(loginManager:options:completion:)`](begindeviceregistration(loginmanager_options_completion_)~ae8260.md) — Initiates the device registration process for the single sign-on extension.
- [`registrationDidComplete()`](registrationdidcomplete().md) — Calls the extension to allow it to complete registration.
