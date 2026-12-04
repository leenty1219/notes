---
title: "kSecCodeInfoTimestamp"
path: /documentation/security/kseccodeinfotimestamp
url: https://developer.apple.com/documentation/security/kseccodeinfotimestamp
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCodeInfoTimestamp

*Global Variable*

A key whose value indicates the actual signing date.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCodeInfoTimestamp: CFString
```

## Discussion

The value is a [`CFDate`](../corefoundation/cfdate.md) object describing the signing date as (securely) certified by a timestamp authority service. This timestamp cannot be falsified by the signer, and is trusted to the same degree as the timestamp service that created the timestamp.
