---
title: "AuthorizationFreeItemSet(_:)"
path: /documentation/security/authorizationfreeitemset(_:)
url: https://developer.apple.com/documentation/security/authorizationfreeitemset(_:)
kind: func
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationFreeItemSet(_:)

*Function*

Frees the memory associated with a set of authorization items.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func AuthorizationFreeItemSet(_ set: UnsafeMutablePointer<AuthorizationItemSet>) -> OSStatus
```

## Parameters

- `set`: A pointer to the authorization set to free.

## Return Value

A result code. See [Authorization Services Result Codes](authorization-services-result-codes.md).

## Discussion

When your application no longer needs the authorization item sets created by the Security Server in the [`AuthorizationCopyRights(_:_:_:_:_:)`](authorizationcopyrights(__________)~bc6f10.md) and [`AuthorizationCopyInfo(_:_:_:)`](authorizationcopyinfo(______)~df7e79.md) functions, call this function to free it.
