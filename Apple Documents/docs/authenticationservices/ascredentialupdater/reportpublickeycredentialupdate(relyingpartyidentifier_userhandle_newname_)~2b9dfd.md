---
title: "reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)"
path: /documentation/authenticationservices/ascredentialupdater/reportpublickeycredentialupdate(relyingpartyidentifier:userhandle:newname:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialupdater/reportpublickeycredentialupdate(relyingpartyidentifier:userhandle:newname:)
kind: method
module: Authentication Services
platforms: "iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)"
---

# reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)

*Instance Method*

Provides credential managers with an update to a credential’s name, such as when changing the user name or email address on an account.

**Availability:** iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)

```swift
final func reportPublicKeyCredentialUpdate(relyingPartyIdentifier: String, userHandle: Data, newName: String) async throws
```

## Parameters

- `relyingPartyIdentifier`: The relying party, typically a website, for which to save the credential.
- `userHandle`: The user identifier.
- `newName`: The new user name for the credential.

## Discussion

This call shares the updated credential data with all credential managers installed on the system.

> **Throws**
>
> This method throws [`ASAuthorizationError`](../asauthorizationerror-swift.struct.md) if the system failed to accept the update.
