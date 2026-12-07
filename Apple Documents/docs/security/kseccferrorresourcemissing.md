---
title: "kSecCFErrorResourceMissing"
path: /documentation/security/kseccferrorresourcemissing
url: https://developer.apple.com/documentation/security/kseccferrorresourcemissing
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCFErrorResourceMissing

*Global Variable*

A key whose value is a URL indicating the location of the missing resource as it is specified in the `CodeResources` file.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCFErrorResourceMissing: CFString
```

## Discussion

This key is present when a non-optional sealed resource is missing.
