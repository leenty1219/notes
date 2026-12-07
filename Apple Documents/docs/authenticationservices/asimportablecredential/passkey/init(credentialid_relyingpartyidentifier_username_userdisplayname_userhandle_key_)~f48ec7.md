---
title: "init(credentialID:relyingPartyIdentifier:userName:userDisplayName:userHandle:key:)"
path: /documentation/authenticationservices/asimportablecredential/passkey/init(credentialid:relyingpartyidentifier:username:userdisplayname:userhandle:key:)
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/passkey/init(credentialid:relyingpartyidentifier:username:userdisplayname:userhandle:key:)
kind: init
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# init(credentialID:relyingPartyIdentifier:userName:userDisplayName:userHandle:key:)

*Initializer*

Creates a passkey instance.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
init(credentialID: Data, relyingPartyIdentifier: String, userName: String, userDisplayName: String, userHandle: Data, key: Data)
```

## Parameters

- `credentialID`: The credential ID associated with this passkey.
- `relyingPartyIdentifier`: The relying party identifier associated with the passkey
- `userName`: The username associated with the passkey.
- `userDisplayName`: The human-readable name associated with the passkey.
- `userHandle`: The user handle associated with the passkey.
- `key`: The private key associated with this passkey.
