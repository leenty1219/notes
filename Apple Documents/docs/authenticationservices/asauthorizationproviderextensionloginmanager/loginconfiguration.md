---
title: "loginConfiguration"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/loginconfiguration
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/loginconfiguration
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# loginConfiguration

*Instance Property*

The current login configuration for the extension.

**Availability:** macOS 13.0+

```swift
@NSCopying var loginConfiguration: ASAuthorizationProviderExtensionLoginConfiguration? { get }
```

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
