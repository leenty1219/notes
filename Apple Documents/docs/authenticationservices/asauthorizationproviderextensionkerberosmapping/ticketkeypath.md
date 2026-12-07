---
title: "ticketKeyPath"
path: /documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/ticketkeypath
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionkerberosmapping/ticketkeypath
kind: property
module: Authentication Services
platforms: "macOS 13.0+"
---

# ticketKeyPath

*Instance Property*

The keypath in the response JSON that uses this set of mappings.

**Availability:** macOS 13.0+

```swift
var ticketKeyPath: String? { get set }
```

## Discussion

If the response tokens from the login contain this keypath, the system uses this mapping to create a Kerberos ticket. The expected response is a JSON dictionary with the supplied key names containing Kerberos ticket values.

## See Also

### Getting the properties

- [`clientNameKeyName`](clientnamekeyname.md) — The key name of the Kerberos client name string.
- [`encryptionKeyTypeKeyName`](encryptionkeytypekeyname.md) — The key name of the Kerberos session key type number.
- [`messageBufferKeyName`](messagebufferkeyname.md) — The key name of the Base 64-encoded Kerberos AS-REP string.
- [`realmKeyName`](realmkeyname.md) — The key name of the Kerberos realm string.
- [`serviceNameKeyName`](servicenamekeyname.md) — The key name of the Kerberos service name string.
- [`sessionKeyKeyName`](sessionkeykeyname.md) — The key name of the Kerberos session key.
