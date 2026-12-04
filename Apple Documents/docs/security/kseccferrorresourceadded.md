---
title: "kSecCFErrorResourceAdded"
path: /documentation/security/kseccferrorresourceadded
url: https://developer.apple.com/documentation/security/kseccferrorresourceadded
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCFErrorResourceAdded

*Global Variable*

A key whose value is a URL pointing to the resource on disk that is not included in the signed resources for the code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCFErrorResourceAdded: CFString
```

## Discussion

This key is present when an unsealed resource is found.
