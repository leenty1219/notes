---
title: "valueLength"
path: /documentation/security/authorizationitem/valuelength
url: https://developer.apple.com/documentation/security/authorizationitem/valuelength
kind: property
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# valueLength

*Instance Property*

The number of bytes in the value field.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var valueLength: Int
```

## Discussion

Set this field to `0` if you set the `value` field to `NULL`.
