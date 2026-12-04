---
title: "ASAuthorizationResult.securityKeyAssertion(_:)"
path: /documentation/authenticationservices/asauthorizationresult/securitykeyassertion(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationresult/securitykeyassertion(_:)
kind: case
module: AuthenticationServices
platforms: "iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+"
---

# ASAuthorizationResult.securityKeyAssertion(_:)

*Case*

A security key credential from an assertion request.

**Availability:** iOS 16.4+, iPadOS 16.4+, Mac Catalyst 16.4+, macOS 13.3+

```swift
case securityKeyAssertion(ASAuthorizationSecurityKeyPublicKeyCredentialAssertion)
```

## See Also

### Authorization results

- [`ASAuthorizationResult.appleID(_:)`](appleid(__)~2ecb23.md) — A credential from an Apple ID authentication.
- [`ASAuthorizationResult.customMethod(_:)`](custommethod(__)~4f9e05.md) — A chosen custom authorization method.
- [`ASAuthorizationResult.passkeyAssertion(_:)`](passkeyassertion(__)~8ba405.md) — A passkey credential from an assertion request.
- [`ASAuthorizationResult.passkeyRegistration(_:)`](passkeyregistration(__)~511357.md) — A new passkey credential from a registration request.
- [`ASAuthorizationResult.password(_:)`](password(__)~f4c3ce.md) — A password credential.
- [`ASAuthorizationResult.securityKeyRegistration(_:)`](securitykeyregistration(__)~452001.md) — A new security key credential from a registration request.
