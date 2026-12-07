---
title: "encryptionKeyTypeKeyName"
path: /documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/encryptionkeytypekeyname
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/encryptionkeytypekeyname
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# encryptionKeyTypeKeyName

*Instance Property*

The key name of the Kerberos session key type number.

**Availability:** macOS 13.0+

```swift
var encryptionKeyTypeKeyName: String? { get set }
```

## Discussion

Ensure the value for this key is the correct encryption type for the session key. See section 7 of [RFC 3962](https://datatracker.ietf.org/doc/html/rfc3962) for more information.

## See Also

### Getting the properties

- [`clientNameKeyName`](clientnamekeyname.md) — The key name of the Kerberos client name string.
- [`messageBufferKeyName`](messagebufferkeyname.md) — The key name of the Base 64-encoded Kerberos AS-REP string.
- [`realmKeyName`](realmkeyname.md) — The key name of the Kerberos realm string.
- [`serviceNameKeyName`](servicenamekeyname.md) — The key name of the Kerberos service name string.
- [`sessionKeyKeyName`](sessionkeykeyname.md) — The key name of the Kerberos session key.
- [`ticketKeyPath`](ticketkeypath.md) — The keypath in the response JSON that uses this set of mappings.
