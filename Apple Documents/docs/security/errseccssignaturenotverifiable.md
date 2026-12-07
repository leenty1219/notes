---
title: "errSecCSSignatureNotVerifiable"
path: /documentation/security/errseccssignaturenotverifiable
url: https://developer.apple.com/documentation/security/errseccssignaturenotverifiable
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errSecCSSignatureNotVerifiable

*Global Variable*

Signature cannot be read.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errSecCSSignatureNotVerifiable: OSStatus { get }
```

## Discussion

This error might be due to a filesystem that maps root to an unprivileged user, for example.
