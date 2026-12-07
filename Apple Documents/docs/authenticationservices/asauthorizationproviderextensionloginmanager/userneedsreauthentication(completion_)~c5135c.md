---
title: "userNeedsReauthentication(completion:)"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginmanager/userneedsreauthentication(completion:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginmanager/userneedsreauthentication(completion:)
kind: method
module: Authentication Services
platforms: "macOS 13.0+"
---

# userNeedsReauthentication(completion:)

*Instance Method*

Requests platform single sign-on to reauthenticate the current user.

**Availability:** macOS 13.0+

```swift
func userNeedsReauthentication(completion: @escaping @Sendable ((any Error)?) -> Void)
```
*Platforms: macOS*

```swift
func userNeedsReauthentication() async throws
```
*Platforms: macOS*

## Parameters

- `completion`: The completion with the error, if any.

## Discussion

Use this method to request reauthentication, such as when revoking or expiring tokens.

## See Also

### Performing authentication

- [`ASAuthorizationProviderExtensionKeyType`](../asauthorizationproviderextensionkeytype.md) — The key types for platform single sign-on.
- [`isDeviceRegistered`](isdeviceregistered.md) — A Boolean value that indicates whether the device completes registration.
- [`isUserRegistered`](isuserregistered.md) — A Boolean value that indicates whether the user completes registration.
- [`loginConfiguration`](loginconfiguration.md) — The current login configuration for the extension.
- [`ssoTokens`](ssotokens.md) — The single sign-on response tokens for the current user and extension.
- [`identity(for:)`](identity(for_)~dab189.md) — Retrieves the identity for the specified platform single sign-on key type.
- [`key(for:)`](key(for_)~2b798b.md) — Retrieves the key for the specified platform single sign-on key type.
