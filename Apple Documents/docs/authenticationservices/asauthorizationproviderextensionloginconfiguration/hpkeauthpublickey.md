---
title: "hpkeAuthPublicKey"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/hpkeauthpublickey
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/hpkeauthpublickey
kind: property
module: Authentication Services
platforms: "macOS 15.0+"
---

# hpkeAuthPublicKey

*Instance Property*

**Availability:** macOS 15.0+

```swift
var hpkeAuthPublicKey: SecKey? { get set }
```

## Discussion

The Authentication public key to be used for HPKE.  Setting this value with changet the mode to Auth or AuthPSK if the hpkePreSharedKey is also set.  This public key is used to authenticate HPKE responses.
