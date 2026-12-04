---
title: "key(for:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/key(for:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/key(for:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# key(for:)

*Instance Method*

Retrieves the key for the specified platform single sign-on key type.

**Availability:** macOS 13.0+

```swift
func key(for keyType: ASAuthorizationProviderExtensionKeyType) -> SecKey?
```

## Parameters

- `keyType`: The key type to retrieve.

## Return Value

The key identity if it exists, or `nil` if it doesn’t.

## Mentioned in

- [Configuring authentication with the identity provider (IdP)](../configuring-authentication-with-the-identity-provider-idp.md)

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`userNeedsReauthentication(completion:)`](userneedsreauthentication(completion_)~c5135c.md) — Requests platform single sign-on to reauthenticate the current user.
