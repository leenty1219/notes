---
title: "registrationDidComplete()"
path: /documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/registrationdidcomplete()
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionregistrationhandler/registrationdidcomplete()
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# registrationDidComplete()

*Instance Method*

Calls the extension to allow it to complete registration.

**Availability:** macOS 13.0+

```swift
optional func registrationDidComplete()
```

## Discussion

The system calls this method once after all current registration calls complete. The extension may free any resources it allocates during registration.

## See Also

### Registering users and devices

- [`beginDeviceRegistration(loginManager:options:completion:)`](begindeviceregistration(loginmanager_options_completion_)~ae8260.md) — Initiates the device registration process for the single sign-on extension.
- [`beginUserRegistration(loginManager:userName:method:options:completion:)`](beginuserregistration(loginmanager_username_method_options_completion_)~c73d80.md) — Initiates the user registration process for the user and the single sign-on extension.
