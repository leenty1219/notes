---
title: "init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)"
path: /documentation/authenticationservices/aspasskeycredentialidentity/init(relyingpartyidentifier:username:credentialid:userhandle:recordidentifier:)-7u7p1
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/init(relyingpartyidentifier:username:credentialid:userhandle:recordidentifier:)-7u7p1
kind: init
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)

*Initializer*

Initializes a passkey credential identity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
convenience init(relyingPartyIdentifier: String, userName: String, credentialID: Data, userHandle: Data, recordIdentifier: String? = nil)
```

## Parameters

- `relyingPartyIdentifier`: The relying party identifier associated with this credential.
- `userName`: The username associated with this credential.
- `credentialID`: The credential identifier for this credential.
- `userHandle`: The user handle associated with this credential.
- `recordIdentifier`: The record identifier for this credential.

## See Also

### Creating a credential identity

- [`init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)`](init(relyingpartyidentifier_username_credentialid_userhandle_recordidentifier_)-9iuhb~fad0b2.md) — Creates and initializes a passkey credential identity.
