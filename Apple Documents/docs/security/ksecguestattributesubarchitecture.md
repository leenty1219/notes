---
title: "kSecGuestAttributeSubarchitecture"
path: /documentation/security/ksecguestattributesubarchitecture
url: https://developer.apple.com/documentation/security/ksecguestattributesubarchitecture
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecGuestAttributeSubarchitecture

*Global Variable*

A key whose value is a number representing the CPU subtype under which the guest code is designed to run.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecGuestAttributeSubarchitecture: CFString
```

## Discussion

See the ARCH(3) manual page for a list of possible CPU subtypes.
