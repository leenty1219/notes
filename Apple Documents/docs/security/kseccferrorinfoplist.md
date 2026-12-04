---
title: "kSecCFErrorInfoPlist"
path: /documentation/security/kseccferrorinfoplist
url: https://developer.apple.com/documentation/security/kseccferrorinfoplist
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kSecCFErrorInfoPlist

*Global Variable*

A key whose value is a Core Foundation object identifying the invalid component or key in the dictionary.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
let kSecCFErrorInfoPlist: CFString
```

## Discussion

This key is present when the `Info.plist` dictionary or other component has been found to be invalid.
