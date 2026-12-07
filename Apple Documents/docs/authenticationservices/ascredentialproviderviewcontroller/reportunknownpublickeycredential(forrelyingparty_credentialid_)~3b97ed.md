---
title: "reportUnknownPublicKeyCredential(forRelyingParty:credentialID:)"
path: /documentation/authenticationservices/ascredentialproviderviewcontroller/reportunknownpublickeycredential(forrelyingparty:credentialid:)
url: https://developer.apple.com/documentation/authenticationservices/ascredentialproviderviewcontroller/reportunknownpublickeycredential(forrelyingparty:credentialid:)
kind: method
module: Authentication Services
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# reportUnknownPublicKeyCredential(forRelyingParty:credentialID:)

*Instance Method*

Receives a report from the system that a relying party indicated a passkey credential is invalid.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
func reportUnknownPublicKeyCredential(forRelyingParty relyingParty: String, credentialID: Data)
```

## Parameters

- `relyingParty`: The relying party, typically a website, for which to update the credential.
- `credentialID`: An identifier that uniquely identifies the passkey.

## Discussion

The system calls this method when a relying party reports an invalid passkey by calling [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](../ascredentialupdater/reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md). Your manager can hide or remove the credential after it receives this report.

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
- [`reportPublicKeyCredentialUpdate(forRelyingParty:userHandle:newName:)`](reportpublickeycredentialupdate(forrelyingparty_userhandle_newname_)~5bb6c1.md) — Receives a report from the system that a relying party indicated that a passkey’s user name updated.
- [`reportUnusedPasswordCredential(forDomain:userName:)`](reportunusedpasswordcredential(fordomain_username_)~015140.md) — Receives a report from the system that a relying party indicatd that a password credential isn’t needed anymore for a given user name.
