---
title: "kAuthorizationEnvironmentIcon"
path: /documentation/security/kauthorizationenvironmenticon
url: https://developer.apple.com/documentation/security/kauthorizationenvironmenticon
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kAuthorizationEnvironmentIcon

*Global Variable*

The type for an authorization item containing the name of the item that should be passed into the environment when specifying an alternate icon.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kAuthorizationEnvironmentIcon: String { get }
```

## Discussion

The value should be a full path to an image compatible with the NSImage class.
