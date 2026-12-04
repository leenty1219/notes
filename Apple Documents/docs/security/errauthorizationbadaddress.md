---
title: "errAuthorizationBadAddress"
path: /documentation/security/errauthorizationbadaddress
url: https://developer.apple.com/documentation/security/errauthorizationbadaddress
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errAuthorizationBadAddress

*Global Variable*

The requested socket address is invalid.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errAuthorizationBadAddress: OSStatus { get }
```

## Discussion

The socket address must be in the range (0, 1023) inclusive.
