---
title: "errSecCSUnsupportedGuestAttributes"
path: /documentation/security/errseccsunsupportedguestattributes
url: https://developer.apple.com/documentation/security/errseccsunsupportedguestattributes
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# errSecCSUnsupportedGuestAttributes

*Global Variable*

Cannot locate guest code using this attribute set.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var errSecCSUnsupportedGuestAttributes: OSStatus { get }
```

## Discussion

When calling the [`SecHostCreateGuest`](sechostcreateguest.md) function or the [`SecCodeCopyGuestWithAttributes(_:_:_:_:)`](seccodecopyguestwithattributes(________)~fd79aa.md) function, you passed a key that either isn’t understood, recognized, or supported.
