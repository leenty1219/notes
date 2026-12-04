---
title: "ASCredentialUpdater"
path: /documentation/authenticationservices/ascredentialupdater
url: https://developer.apple.com/documentation/authenticationservices/ascredentialupdater
kind: class
module: Authentication Services
platforms: "iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)"
---

# ASCredentialUpdater

*Class*

A class to pass credential update events to credential managers enabled on the system.

**Availability:** iOS 26.0+ (deprecated 26.2), iPadOS 26.0+ (deprecated 26.2), Mac Catalyst 26.0+ (deprecated 26.2), macOS 26.0+ (deprecated 26.2), visionOS 26.0+ (deprecated 26.2)

```swift
final class ASCredentialUpdater
```

## Overview

The `ASCredentialUpdater` implements the functionality of the WebAuthn Signal API, allowing apps to update credential managers with information about existing credentials. By informing credential managers of updated, removed, or revoked credentials, the credential managers can stay synchronized with the credential information of the person using the device.

Use `ASCredendialUpdater` in the following scenarios:

- **Updating passkey metadata**: The system UI represents passkeys by a “user name”, set when the passkey is created. This field is usually a user name or email address. If your app allows the person using it to change the user name for their account, use [`reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)`](ascredentialupdater/reportpublickeycredentialupdate(relyingpartyidentifier_userhandle_newname_)~2b9dfd.md) to relay that information to credential managers.
- **Removing revoked passkeys**: Your app and its related services may allow someone using it to remove passkeys associated with their account, or delete the account entirely. Use [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](ascredentialupdater/reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md) to inform credential managers of this deletion, so the passkeys aren’t shown in future login flows.
- **Removing passwords**: When you’re confident the person using your app has transitioned to using a passkey to sign in and no longer requires a password fallback to sign in, you can direct credential managers to remove or hide passwords with [`reportUnusedPasswordCredential(domain:userName:)`](ascredentialupdater/reportunusedpasswordcredential(domain_username_)~12c4ad.md). This prevents the now invalid passwords from appearing in the UI.

The following example shows how an app might use this class when processing various sign-in and account-management events:

```swift
import AuthenticationServices

let credentialUpdater = ASCredentialUpdater()

func handleSuccessfulPasskeySignIn() {
    ...
    // Update passkey if the username changed on the account.
    try credentialUpdater.reportPublicKeyCredentialUpdate(relyingPartyIdentifier:"example.com", userHandle:userData, newName: "name")
    
    // Report accepted credentials.
    try credentialUpdater.reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:"example.com", userHandle:userData, allowedCredentialIDs:[credentialID1, credentailID2])
    
    // Remove or hide stale password.
    try credentialUpdater.reportUnusedPasswordCredential(domain: "example.com", username:"user")
}

func handleFailedPasskeySignIn() {
    ...
    // Remove or hide invalid passkey.
    try credentialUpdater.reportUnknownPublicKeyCredential(relyingPartyIdentifier:"example.com", credentialID:credentialIDData)
}

func handleAccountAccountDeletion() {
    ...
    try credentialUpdater.reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:"example.com", userHandle:userData, allowedCredentialIDs:[])
    try credentialUpdater.reportUnusedPasswordCredential(domain: "example.com", username:"user")
}
```

> **Note**
>
> To protect the privacy of the person using the app, this class’s methods don’t indicate whether their operations succeeded. A successful call only indicates that the parameters were well formed.

## Topics

### Creating a credential updater

- [`init()`](ascredentialupdater/init().md) — Creates an instance of the credential updater class. *(deprecated)*

### Reporting accepted credentials

- [`reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:userHandle:acceptedCredentialIDs:)`](ascredentialupdater/reportallacceptedpublickeycredentials(relyingpartyidentifier_userhandle_acceptedcredentialids_)~85c0ce.md) — Provides credential managers with a snapshot of all credential identifiers accepted for a given user handle. *(deprecated)*

### Reporting updated credentials

- [`reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)`](ascredentialupdater/reportpublickeycredentialupdate(relyingpartyidentifier_userhandle_newname_)~2b9dfd.md) — Provides credential managers with an update to a credential’s name, such as when changing the user name or email address on an account. *(deprecated)*

### Reporting unused and unknown credentials

- [`reportUnusedPasswordCredential(domain:userName:)`](ascredentialupdater/reportunusedpasswordcredential(domain_username_)~12c4ad.md) — Informs credential managers that a password is no longer in use. *(deprecated)*
- [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](ascredentialupdater/reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md) — Informs credential managers that a specific credential is unknown or no longer accepted. *(deprecated)*
