---
title: "ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState"
path: /documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserpublickeycredentialmanager/authorizationstate
kind: enum
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState

*Enumeration*

An enumeration of values that indicate whether the browser app has access to a person’s passkeys.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
enum AuthorizationState
```

## Topics

### Passkey access states

- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.authorized`](authorizationstate/authorized.md) — Someone allows the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.denied`](authorizationstate/denied.md) — Someone forbids the browser app to use passkeys stored in the keychain, and managed by third-party credential manager apps.
- [`ASAuthorizationWebBrowserPublicKeyCredentialManager.AuthorizationState.notDetermined`](authorizationstate/notdetermined.md) — The person has yet to choose whether to allow the browser app to access passkeys stored on the keychain, or managed by third-party credential managers.

### Initializers

- [`init(rawValue:)`](authorizationstate/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting access to passkeys

- [`authorizationStateForPlatformCredentials`](authorizationstateforplatformcredentials.md) — Returns a value that indicates whether the browser app has access to a person’s passkeys.
- [`requestAuthorizationForPublicKeyCredentials(_:)`](requestauthorizationforpublickeycredentials(__)~a357e3.md) — Requests a person’s permission to use their passkeys.
