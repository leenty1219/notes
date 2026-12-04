---
title: "isDeviceRegistered"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/isdeviceregistered
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/isdeviceregistered
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# isDeviceRegistered

*Instance Property*

A Boolean value that indicates whether the device completes registration.

**Availability:** macOS 13.0+

```swift
var isDeviceRegistered: Bool { get }
```

## Discussion

Returns [`true`](../../swift/true.md) if the current device completes registration.

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isUserRegistered`](isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
