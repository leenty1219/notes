---
title: "ASCredentialDataManager"
path: /documentation/authenticationservices/ascredentialdatamanager
url: https://developer.apple.com/documentation/authenticationservices/ascredentialdatamanager
kind: class
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+"
---

# ASCredentialDataManager

*Class*

This class allows submitting credentials and events to any credential manager enabled on the system.

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, macOS 26.2+, visionOS 26.2+

```swift
final class ASCredentialDataManager
```

## Overview

By informing credential managers of new, updated, removed, or revoked credentials, they can stay synchronized with the credential information of the person using the device.

In order to protect the user’s privacy, `ASCredentialDataManager` does not indicate whether the operation succeeded. A successful call only indicates that the parameters passed were well formed.

## Topics

### Initializers

- [`init()`](ascredentialdatamanager/init().md)

### Instance Methods

- [`reportAllAcceptedPublicKeyCredentials(relyingPartyIdentifier:userHandle:acceptedCredentialIDs:)`](ascredentialdatamanager/reportallacceptedpublickeycredentials(relyingpartyidentifier_userhandle_acceptedcredentialids_)~85c0ce.md) — Report a snapshot of all the credentialIDs that will be accepted for a `userHandle`. Credentials not present in the `acceptedCredentialIDs` may be removed or hidden by a password manager. Relying party may choose to perform this periodic...
- [`reportPublicKeyCredentialUpdate(relyingPartyIdentifier:userHandle:newName:)`](ascredentialdatamanager/reportpublickeycredentialupdate(relyingpartyidentifier_userhandle_newname_)~2b9dfd.md) — Report an update to a credential’s name, such as when changing the user name on an account. This information is shared with all password managers enabled in the system.
- [`reportUnknownPublicKeyCredential(relyingPartyIdentifier:credentialID:)`](ascredentialdatamanager/reportunknownpublickeycredential(relyingpartyidentifier_credentialid_)~e53a73.md) — Report that a specific credential is unknown or no longer accepted. The credential may be removed or hidden by a password manager. This information is shared with all password managers enabled in the system.
- [`reportUnusedPasswordCredential(domain:userName:)`](ascredentialdatamanager/reportunusedpasswordcredential(domain_username_)~12c4ad.md) — Report an unused password credential for a given domain and username. Password managers may remove or hide the password credential. This information is shared with all password managers enabled in the system.
- [`save(password:for:title:anchor:)`](ascredentialdatamanager/save(password_for_title_anchor_)~afd5da.md) — Save or update a password credential to the user’s preferred password manager in the system.
