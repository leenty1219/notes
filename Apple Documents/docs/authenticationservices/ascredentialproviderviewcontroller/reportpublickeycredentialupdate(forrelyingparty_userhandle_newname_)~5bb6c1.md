---
title: "reportPublicKeyCredentialUpdate(forRelyingParty:userHandle:newName:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/reportpublickeycredentialupdate(forrelyingparty:userhandle:newname:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/reportpublickeycredentialupdate(forrelyingparty:userhandle:newname:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# reportPublicKeyCredentialUpdate(forRelyingParty:userHandle:newName:)

*Instance Method*

Receives a report from the system that a relying party indicated that a passkey’s user name updated.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func reportPublicKeyCredentialUpdate(forRelyingParty relyingParty: String, userHandle: Data, newName: String)
```

## Parameters

- `relyingParty`: The relying party, typically a website, for which to save the credential.
- `userHandle`: The user identifier.
- `newName`: The new user name for the credential.

## Discussion

The system calls this method when a relying party sends an updated user name by calling [`reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)`](../ascredentialupdater/reportpublickeycredentialupdate(relyingpartyidentifier_userhandle_newname_)~2b9dfd.md).

> **Important**
>
> Perform any updates in the background and don’t show a blocking UI or any error.

To indicate support for this feature, add the key `SupportsCredentialUpdate` with a value of `YES` under the `ASCredentialProviderExtensionCapabilities` dictionary in your app’s information property list:

```not specified
Info.plist
├─ NSExtension
    ├─ NSExtensionAttributes
        ├─ ASCredentialProviderExtensionCapabilities
            ├─ SupportsCredentialUpdate => YES
```

## See Also

### Receiving credential updates

- [`reportAllAcceptedPublicKeyCredentials(forRelyingParty:userHandle:acceptedCredentialIDs:)`](reportallacceptedpublickeycredentials(forrelyingparty_userhandle_acceptedcredentialids_)~1da2ba.md) — Receives a report from the system that a relying party sent a snapshot of all accepted credentials for an account.
- [`reportUnknownPublicKeyCredential(forRelyingParty:credentialID:)`](reportunknownpublickeycredential(forrelyingparty_credentialid_)~3b97ed.md) — Receives a report from the system that a relying party indicated a passkey credential is invalid.
- [`reportUnusedPasswordCredential(forDomain:userName:)`](reportunusedpasswordcredential(fordomain_username_)~015140.md) — Receives a report from the system that a relying party indicatd that a password credential isn’t needed anymore for a given user name.
