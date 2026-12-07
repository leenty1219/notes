---
title: "initWithRelyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:"
path: /documentation/authenticationservices/aspasskeycredentialidentity/initwithrelyingpartyidentifier:username:credentialid:userhandle:recordidentifier:
url: https://developer.apple.com/documentation/authenticationservices/aspasskeycredentialidentity/initwithrelyingpartyidentifier:username:credentialid:userhandle:recordidentifier:
kind: method
module: Authentication Services
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# initWithRelyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:

*Instance Method*

Initializes a passkey credential identity.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```occ
- (instancetype) initWithRelyingPartyIdentifier:(NSString *) relyingPartyIdentifier userName:(NSString *) userName credentialID:(NSData *) credentialID userHandle:(NSData *) userHandle recordIdentifier:(NSString *) recordIdentifier;
```

## Parameters

- `relyingPartyIdentifier`: The relying party identifier associated with this credential.
- `userName`: The username associated with this credential.
- `credentialID`: The credential identifier for this credential.
- `userHandle`: The user handle associated with this credential.
- `recordIdentifier`: The record identifier for this credential.

## Return Value

The initialized credential identity.

## See Also

### Creating a credential identity

- [`init(relyingPartyIdentifier:userName:credentialID:userHandle:recordIdentifier:)`](init(relyingpartyidentifier_username_credentialid_userhandle_recordidentifier_)-9iuhb~fad0b2.md) — Creates and initializes a passkey credential identity.
