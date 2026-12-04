---
title: "AuthorizationString"
path: /documentation/security/authorizationstring
url: https://developer.apple.com/documentation/security/authorizationstring
kind: typealias
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationString

*Type Alias*

A zero-terminated string in UTF-8 encoding.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
typealias AuthorizationString = UnsafePointer<CChar>
```

## Discussion

Use this in a call to the [`AuthorizationCopyInfo(_:_:_:)`](authorizationcopyinfo(______)~df7e79.md) function for the `tag` parameter.
