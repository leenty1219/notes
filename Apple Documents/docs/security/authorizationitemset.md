---
title: "AuthorizationItemSet"
path: /documentation/security/authorizationitemset
url: https://developer.apple.com/documentation/security/authorizationitemset
kind: struct
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationItemSet

*Structure*

A structure containing a set of authorization items.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
struct AuthorizationItemSet
```

## Overview

Because it is actually a set, the list of items should not contain any duplicates.

## Topics

### Initializers

- [`init()`](authorizationitemset/init().md) — Initializes an authorization item set.
- [`init(count:items:)`](authorizationitemset/init(count_items_)~f09c14.md) — Initializes an authorization item set with the given items.

### Instance Properties

- [`count`](authorizationitemset/count.md) — The number of elements in the `items` array.
- [`items`](authorizationitemset/items.md) — A pointer to an array of authorization items.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
