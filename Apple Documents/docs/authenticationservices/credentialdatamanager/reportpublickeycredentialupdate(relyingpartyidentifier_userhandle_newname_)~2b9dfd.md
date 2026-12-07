---
title: "reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)"
path: /documentation/authenticationservices/credentialdatamanager/reportpublickeycredentialupdate(relyingpartyidentifier:userhandle:newname:)
url: https://developer.apple.com/documentation/authenticationservices/credentialdatamanager/reportpublickeycredentialupdate(relyingpartyidentifier:userhandle:newname:)
kind: method
module: AuthenticationServices
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)

*Instance Method*

Report an update to a credential’s name, such as when changing the user name on an account. This information is shared with all password managers enabled in the system.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
@MainActor func reportPublicKeyCredentialUpdate(relyingPartyIdentifier: String, userHandle: Data, newName: String) async throws
```

## Parameters

- `relyingPartyIdentifier`: Relying party (website) that the credential is saved for.
- `userHandle`: User identifier.
- `newName`: The new user name for the credential.

## Discussion

> **Throws**
>
> `ASAuthorizationError` if the system failed to accept the update.
