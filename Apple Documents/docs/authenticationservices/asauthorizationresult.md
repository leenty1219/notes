---
title: "ASAuthorizationResult"
path: /documentation/authenticationservices/asauthorizationresult
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationresult
kind: enum
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# ASAuthorizationResult

*Enumeration*

Describes the outcome of a successful authorization request.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
enum ASAuthorizationResult
```

## Topics

### Authorization results

- [`ASAuthorizationResult.appleID(_:)`](asauthorizationresult/appleid(__)~2ecb23.md) — A credential from an Apple ID authentication.
- [`ASAuthorizationResult.customMethod(_:)`](asauthorizationresult/custommethod(__)~4f9e05.md) — A chosen custom authorization method.
- [`ASAuthorizationResult.passkeyAssertion(_:)`](asauthorizationresult/passkeyassertion(__)~8ba405.md) — A passkey credential from an assertion request.
- [`ASAuthorizationResult.passkeyRegistration(_:)`](asauthorizationresult/passkeyregistration(__)~511357.md) — A new passkey credential from a registration request.
- [`ASAuthorizationResult.password(_:)`](asauthorizationresult/password(__)~f4c3ce.md) — A password credential.
- [`ASAuthorizationResult.securityKeyAssertion(_:)`](asauthorizationresult/securitykeyassertion(__)~ca2742.md) — A security key credential from an assertion request.
- [`ASAuthorizationResult.securityKeyRegistration(_:)`](asauthorizationresult/securitykeyregistration(__)~452001.md) — A new security key credential from a registration request.

### Enumeration Cases

- [`ASAuthorizationResult.passkeyAccountCreation(_:)`](asauthorizationresult/passkeyaccountcreation(__)~862e5f.md) — A newly created passkey credential and associated user information resulting from an account creation request.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorization requests

- [`ASAuthorizationController`](asauthorizationcontroller.md) — A controller that manages authorization requests that a provider creates.
- [`AuthorizationController`](authorizationcontroller.md) — A SwiftUI environment value that views use to perform authorization requests.
