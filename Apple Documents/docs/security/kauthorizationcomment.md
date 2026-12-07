---
title: "kAuthorizationComment"
path: /documentation/security/kauthorizationcomment
url: https://developer.apple.com/documentation/security/kauthorizationcomment
kind: var
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# kAuthorizationComment

*Global Variable*

Indicates comments for a rule.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var kAuthorizationComment: String { get }
```

## Discussion

The comments appear in the policy database for the administrator to understand what the rule is for. Rule comments are not the same as localized descriptions which are presented to the user.
