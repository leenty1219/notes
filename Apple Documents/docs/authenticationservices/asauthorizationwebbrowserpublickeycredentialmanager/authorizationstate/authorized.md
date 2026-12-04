---
title: "ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.authorized"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate/authorized
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate/authorized
kind: case
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.authorized

*Case*

Someone allows the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
case authorized
```

## Mentioned in

- [Authenticating people by using passkeys in browser apps](../../authenticating-people-by-using-passkeys-in-browser-apps.md)

## Discussion

The person can change their decision by navigating to Passkeys Access for Web Browsers, in the Privacy & Security pane in Settings.

## See Also

### Passkey access states

- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.denied`](denied.md) — Someone forbids the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.notDetermined`](notdetermined.md) — The person has yet to choose whether to allow the browser app to access passkeys stored on the keychain, or managed by third-party credential managers.
