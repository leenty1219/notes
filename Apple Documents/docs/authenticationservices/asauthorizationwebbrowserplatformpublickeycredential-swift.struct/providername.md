---
title: "providerName"
path: /documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredential-swift.struct/providername
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationwebbrowserplatformpublickeycredential-swift.struct/providername
kind: property
module: Authentication Services
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.0+, macOS 14.0+"
---

# providerName

*Instance Property*

The name of the app that manages this credential, or “iCloud Keychain” if it’s the operating system.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.0+, macOS 14.0+

```swift
let providerName: String
```

## See Also

### Describing credentials

- [`customTitle`](customtitle.md) — A string the person can supply to describe this credential.
- [`name`](name.md) — The user name for the account associated with this credential.
- [`relyingParty`](relyingparty.md) — The relying party that issues challenges for this credential.
- [`userHandle`](userhandle.md) — A unique identifier for the user account at the relying party.
