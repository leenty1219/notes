---
title: "items"
path: /documentation/security/authorizationitemset/items
url: https://developer.apple.com/documentation/security/authorizationitemset/items
kind: property
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# items

*Instance Property*

A pointer to an array of authorization items.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var items: UnsafeMutablePointer<AuthorizationItem>?
```

## Discussion

If `count` is greater than `1`, `items` points to the first item in an array of such items. You should set this parameter to `NULL` if there are no items.

Ensure that the array of items does not contain duplicates because it actually represents a set.
