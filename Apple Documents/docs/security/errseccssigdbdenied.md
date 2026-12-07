---
title: "errSecCSSigDBDenied"
path: /documentation/security/errseccssigdbdenied
url: https://developer.apple.com/documentation/security/errseccssigdbdenied
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errSecCSSigDBDenied

*Global Variable*

Access to signature database denied.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errSecCSSigDBDenied: OSStatus { get }
```

## Discussion

This error is returned when the system is attempting to sign unsigned code ad-hoc and couldn’t write to the signature database because of a permission problem.
