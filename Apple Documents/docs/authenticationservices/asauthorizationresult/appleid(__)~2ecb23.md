---
title: "ASAuthorizationResult.appleID(_:)"
path: /documentation/authenticationservices/asauthorizationresult/appleid(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationresult/appleid(_:)
kind: case
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+"
---

# ASAuthorizationResult.appleID(_:)

*Case*

A credential from an Apple ID authentication.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+, tvOS 16.4+, visionOS 1.0+, watchOS 9.4+

```swift
case appleID(ASAuthorizationAppleIDCredential)
```

## See Also

### Authorization results

- [`ASAuthorizationResult.customMethod(_:)`](custommethod(__)~4f9e05.md) — A chosen custom authorization method.
- [`ASAuthorizationResult.passkeyAssertion(_:)`](passkeyassertion(__)~8ba405.md) — A passkey credential from an assertion request.
- [`ASAuthorizationResult.passkeyRegistration(_:)`](passkeyregistration(__)~511357.md) — A new passkey credential from a registration request.
- [`ASAuthorizationResult.password(_:)`](password(__)~f4c3ce.md) — A password credential.
- [`ASAuthorizationResult.securityKeyAssertion(_:)`](securitykeyassertion(__)~ca2742.md) — A security key credential from an assertion request.
- [`ASAuthorizationResult.securityKeyRegistration(_:)`](securitykeyregistration(__)~452001.md) — A new security key credential from a registration request.
