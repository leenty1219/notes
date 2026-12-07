---
title: "errAuthorizationDenied"
path: /documentation/security/errauthorizationdenied
url: https://developer.apple.com/documentation/security/errauthorizationdenied
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errAuthorizationDenied

*Global Variable*

The Security Server denied authorization for one or more requested rights.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errAuthorizationDenied: OSStatus { get }
```

## Discussion

This error is also returned if there was no definition found in the policy database, or a definition could not be created.
