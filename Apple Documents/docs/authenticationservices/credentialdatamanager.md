---
title: "CredentialDataManager"
path: /documentation/authenticationservices/credentialdatamanager
url: https://developer.apple.com/documentation/authenticationservices/credentialdatamanager
kind: struct
module: AuthenticationServices
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# CredentialDataManager

*Structure*

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
@MainActor struct CredentialDataManager
```

## Topics

### Instance Methods

- [`reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:userHandle:acceptedCredentialIDs:)`](credentialdatamanager/reportallacceptedpublickeycredentials(relyingpartyidentifier_userhandle_acceptedcredentialids_)~85c0ce.md) — Report a snapshot of all the credentialIDs that will be accepted for a `userHandle`. Credentials not present in the `acceptedCredentialIDs` may be removed or hidden by a password manager. Relying party may choose to perform this periodic...
- [`reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)`](credentialdatamanager/reportpublickeycredentialupdate(relyingpartyidentifier_userhandle_newname_)~2b9dfd.md) — Report an update to a credential’s name, such as when changing the user name on an account. This information is shared with all password managers enabled in the system.
- [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](credentialdatamanager/reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md) — Report that a specific credential is unknown or no longer accepted. The credential may be removed or hidden by a password manager. This information is shared with all password managers enabled in the system.
- [`reportUnusedPasswordCredential(domain:userName:)`](credentialdatamanager/reportunusedpasswordcredential(domain_username_)~12c4ad.md) — Report an unused password credential for a given domain and username. Password managers may remove or hide the password credential. This information is shared with all password managers enabled in the system.
- [`save(password:for:title:)`](credentialdatamanager/save(password_for_title_)~80b437.md) — Save or update a password credential to the user’s preferred password manager in the system.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
