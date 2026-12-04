---
title: "requestAuthorizationForPublicKeyCredentials(_:)"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/requestauthorizationforpublickeycredentials(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/requestauthorizationforpublickeycredentials(_:)
kind: method
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# requestAuthorizationForPublicKeyCredentials(_:)

*Instance Method*

Requests a person’s permission to use their passkeys.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
func requestAuthorizationForPublicKeyCredentials(_ completionHandler: @escaping @Sendable (ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS*

```swift
func requestAuthorizationForPublicKeyCredentials() async -> ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS*

## Parameters

- `completionHandler`: A block you provide that the operating system calls when the request is completed.

## Mentioned in

- [Authenticating people by using passkeys in browser apps](../authenticating-people-by-using-passkeys-in-browser-apps.md)

## See Also

### Requesting access to passkeys

- [`authorizationStateForPlatformCredentials`](authorizationstateforplatformcredentials.md) — Returns a value that indicates whether the browser app has access to a person’s passkeys.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState`](authorizationstate.md) — An enumeration of values that indicate whether the browser app has access to a person’s passkeys.
