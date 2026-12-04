---
title: "init(count:items:)"
path: /documentation/security/authorizationitemset/init(count:items:)
url: https://developer.apple.com/documentation/security/authorizationitemset/init(count:items:)
kind: init
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(count:items:)

*Initializer*

Initializes an authorization item set with the given items.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(count: UInt32, items: UnsafeMutablePointer<AuthorizationItem>?)
```

## Parameters

- `count`: The number of items in the `items` array.
- `items`: A pointer to the first authorization item in an array of items.
