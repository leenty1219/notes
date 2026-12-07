---
title: "identity(for:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/identity(for:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/identity(for:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# identity(for:)

*Instance Method*

Retrieves the identity for the specified platform single sign-on key type.

**Availability:** macOS 13.0+

```swift
func identity(for keyType: ASAuthorizationProviderExtensionKeyType) -> SecIdentity?
```

## Parameters

- `keyType`: The key type to retrieve.

## Return Value

The identity if it exists, or `nil` if it doesn’t.

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`key(for:)`](key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
