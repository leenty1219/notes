---
title: "kSecDigestHMACKeyAttribute"
path: /documentation/security/ksecdigesthmackeyattribute
url: https://developer.apple.com/documentation/security/ksecdigesthmackeyattribute
kind: var
module: Security
platforms: "macOS 10.7+ (deprecated 13.0)"
---

# kSecDigestHMACKeyAttribute

*Global Variable*

The key for HMAC operation.

**Availability:** macOS 10.7+ (deprecated 13.0)

```swift
let kSecDigestHMACKeyAttribute: CFString
```

## Discussion

The value is a [`CFData`](../corefoundation/cfdata.md) object that specifies the key when [`kSecDigestTypeAttribute`](ksecdigesttypeattribute.md) attribute is set to one of the HMAC options listed in [Digest Types](transform-attributes.md#Digest-Types). If this value is not set, the transform will assume a zero length key.
