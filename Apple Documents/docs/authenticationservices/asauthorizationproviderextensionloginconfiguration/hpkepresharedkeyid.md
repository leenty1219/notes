---
title: "hpkePreSharedKeyID"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/hpkepresharedkeyid
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/hpkepresharedkeyid
kind: property
module: Authentication Services
platforms: "macOS 15.0+"
---

# hpkePreSharedKeyID

*Instance Property*

**Availability:** macOS 15.0+

```swift
var hpkePreSharedKeyID: Data? { get set }
```

## Discussion

The PreSharedKey Id to be used for HPKE PSK or AuthPSK mode.  This is requred if the hpkePreSharedKey is set.
