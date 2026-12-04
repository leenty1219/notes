---
title: "messageBufferKeyName"
path: /documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/messagebufferkeyname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/messagebufferkeyname
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# messageBufferKeyName

*Instance Property*

The key name of the Base 64-encoded Kerberos AS-REP string.

**Availability:** macOS 13.0+

```swift
var messageBufferKeyName: String? { get set }
```

## See Also

### Getting the properties

- [`clientNameKeyName`](clientnamekeyname.md) — The key name of the Kerberos client name string.
- [`encryptionKeyTypeKeyName`](encryptionkeytypekeyname.md) — The key name of the Kerberos session key type number.
- [`realmKeyName`](realmkeyname.md) — The key name of the Kerberos realm string.
- [`serviceNameKeyName`](servicenamekeyname.md) — The key name of the Kerberos service name string.
- [`sessionKeyKeyName`](sessionkeykeyname.md) — The key name of the Kerberos session key.
- [`ticketKeyPath`](ticketkeypath.md) — The keypath in the response JSON that uses this set of mappings.
