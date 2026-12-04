---
title: "ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.denied"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate/denied
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate/denied
kind: case
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.denied

*Case*

Someone forbids the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
case denied
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](../../authenticating-people-by-using-passkeys-in-browser-apps.md)

## Discussion

The person can change their decision by navigating to Passkeys Access for Web Browsers, in the Privacy & Security pane in Settings.

## See Also

### Passkey access states

- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.authorized`](authorized.md) — Someone allows the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.notDetermined`](notdetermined.md) — The person has yet to choose whether to allow the browser app to access passkeys stored on the keychain, or managed by third-party credential managers.
