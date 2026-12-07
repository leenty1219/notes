---
title: "reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)"
path: /documentation/authenticationservices/ascredentialupdater/reportunknownpublickeycredential(relyingpartyidentifier:credentialid:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialupdater/reportunknownpublickeycredential(relyingpartyidentifier:credentialid:)
kind: method
module: Authentication Services
platforms: "iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)"
---

# reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)

*Instance Method*

Informs credential managers that a specific credential is unknown or no longer accepted.

**Availability:** iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)

```swift
final func reportUnknownPublicKeyCredential(relyingPartyIdentifier: String, credentialID: Data) async throws
```

## Parameters

- `relyingPartyIdentifier`: The relying party, typically a website, for which to update the credential.
- `credentialID`: An identifier that uniquely identifies this credential.

## Discussion

Credential managers can act on this report by removing or hiding the credential.

This call shares the updated credential data with all credential managers installed on the system.

> **Throws**
>
> This method throws [`ASAuthorizationError`](../asauthorizationerror-swift.struct.md) if the system failed to accept the update.

## See Also

### Reporting unused and unknown credentials

- [`reportUnusedPasswordCredential(domain:userName:)`](reportunusedpasswordcredential(domain_username_)~12c4ad.md) — Informs credential managers that a password is no longer in use. *(deprecated)*
