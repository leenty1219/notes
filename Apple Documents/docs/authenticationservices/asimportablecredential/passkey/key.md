---
title: "key"
path: /documentation/authenticationservices/asimportablecredential/passkey/key
url: https://developer.apple.com/documentation/authenticationservices/asimportablecredential/passkey/key
kind: property
module: Authentication Services
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# key

*Instance Property*

The private key associated with this passkey.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
var key: Data
```

## Discussion

This value must be a PKCS#8-formatted byte string, and Base64URL-encoded when encoding to JSON.

## See Also

### Accessing passkey properties

- [`credentialID`](credentialid.md) — The credential ID associated with this passkey.
- [`relyingPartyIdentifier`](relyingpartyidentifier.md) — The relying party identifier associated with the passkey.
- [`userName`](username.md) — The username associated with the passkey.
- [`userDisplayName`](userdisplayname.md) — The human-readable name associated with the passkey.
- [`userHandle`](userhandle.md) — The user handle associated with the passkey.
