---
title: "AuthorizationCopyInfo(_:_:_:)"
path: /documentation/security/authorizationcopyinfo(_:_:_:)
url: https://developer.apple.com/documentation/security/authorizationcopyinfo(_:_:_:)
kind: func
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationCopyInfo(_:_:_:)

*Function*

Retrieves supporting data such as the user name and other information gathered during evaluation of authorization.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func AuthorizationCopyInfo(_ authorization: AuthorizationRef, _ tag: AuthorizationString?, _ info: UnsafeMutablePointer<UnsafeMutablePointer<AuthorizationItemSet>?>) -> OSStatus
```

## Parameters

- `authorization`: An authorization reference referring to the authorization session.
- `tag`: An [`AuthorizationString`](authorizationstring.md) specifying the type of data the Security Server should return. Pass `nil` to retrieve all available information.
- `info`: A pointer to an authorization set the Security Server creates. On return, this set contains side-band authorization data. When this set is no longer needed, free the memory associated with it by calling the function [`AuthorizationFreeItemSet(_:)`](authorizationfreeitemset(__)~1ac6f2.md).

## Return Value

A result code. See [Authorization Services Result Codes](authorization-services-result-codes.md).

## Mentioned in

- [Extending authorization services with plug-ins](extending-authorization-services-with-plug-ins.md)

## Discussion

An authorization plug-in can store the results of an authentication operation by calling the [`SetContextValue`](authorizationcallbacks/setcontextvalue.md) function. You can use the [`AuthorizationCopyInfo(_:_:_:)`](authorizationcopyinfo(______)~df7e79.md) function to retrieve this information.
