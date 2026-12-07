---
title: "reportUnusedPasswordCredential(domain:userName:)"
path: /documentation/authenticationservices/ascredentialupdater/reportunusedpasswordcredential(domain:username:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialupdater/reportunusedpasswordcredential(domain:username:)
kind: method
module: Authentication Services
platforms: "iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)"
---

# reportUnusedPasswordCredential(domain:userName:)

*Instance Method*

Informs credential managers that a password is no longer in use.

**Availability:** iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)

```swift
final func reportUnusedPasswordCredential(domain: String, userName: String) async throws
```

## Parameters

- `domain`: The website domain for which to save the password.
- `userName`: The account user name.

## Discussion

Credential managers can act on this report by removing or hiding the password credential.

This call shares the updated credential data with all enabled credential managers installed on the system.

> **Throws**
>
> This method throws [`ASAuthorizationError`](../asauthorizationerror-swift.struct.md) if the system failed to accept the update. ` if the system failed to accept the update.

## See Also

### Reporting unused and unknown credentials

- [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md) — Informs credential managers that a specific credential is unknown or no longer accepted. *(deprecated)*
