---
title: "errSecCSResourceNotSupported"
path: /documentation/security/errseccsresourcenotsupported
url: https://developer.apple.com/documentation/security/errseccsresourcenotsupported
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errSecCSResourceNotSupported

*Global Variable*

Found an unsupported resource.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errSecCSResourceNotSupported: OSStatus { get }
```

## Discussion

Resources other than directories, plain files, and symbolic links are not supported.
