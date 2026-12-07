---
title: "isUserRegistered"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/isuserregistered
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/isuserregistered
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# isUserRegistered

*Instance Property*

A Boolean value that indicates whether the user completes registration.

**Availability:** macOS 13.0+

```swift
var isUserRegistered: Bool { get }
```

## Discussion

Returns [`true`](../../swift/true.md) if the user completes registration.

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`loginConfiguration`](loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
