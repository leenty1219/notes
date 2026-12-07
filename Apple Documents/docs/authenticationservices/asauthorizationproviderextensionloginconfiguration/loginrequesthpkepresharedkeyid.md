---
title: "loginRequestHPKEPreSharedKeyID"
path: /documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/loginrequesthpkepresharedkeyid
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationproviderextensionloginconfiguration/loginrequesthpkepresharedkeyid
kind: property
module: Authentication Services
platforms: "macOS 15.0+"
---

# loginRequestHPKEPreSharedKeyID

*Instance Property*

**Availability:** macOS 15.0+

```swift
var loginRequestHPKEPreSharedKeyID: Data? { get set }
```

## Discussion

The PreSharedKey Id to be used for HPKE PSK for embedded login assertions.  This is required if the loginRequestHPKEPreSharedKey is set.
