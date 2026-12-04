---
title: "kSecGuestAttributeCanonical"
path: /documentation/security/ksecguestattributecanonical
url: https://developer.apple.com/documentation/security/ksecguestattributecanonical
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecGuestAttributeCanonical

*Global Variable*

A key whose value is the guest code object for that guest.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecGuestAttributeCanonical: CFString
```

## Discussion

This object plus the process ID ([`kSecGuestAttributePid`](ksecguestattributepid.md)) uniquely identify the guest.
