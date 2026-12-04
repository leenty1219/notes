---
title: "AuthorizationContextFlags"
path: /documentation/security/authorizationcontextflags
url: https://developer.apple.com/documentation/security/authorizationcontextflags
kind: enum
module: Security
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# AuthorizationContextFlags

*Enumeration*

The flags that specify whether authentication data should be made available to the authorization client.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```occ
enum AuthorizationContextFlags : UInt32;
```

## Topics

### Constants

- [`kAuthorizationContextFlagExtractable`](authorizationcontextflags/kauthorizationcontextflagextractable.md) — It is possible for the authorization client to use the [`AuthorizationCopyInfo(_:_:_:)`](authorizationcopyinfo(______)~df7e79.md) function to obtain the value.
- [`kAuthorizationContextFlagVolatile`](authorizationcontextflags/kauthorizationcontextflagvolatile.md) — The value is not saved for the authorization client.
- [`kAuthorizationContextFlagSticky`](authorizationcontextflags/kauthorizationcontextflagsticky.md) — This data persists through an interrupted or failed evaluation.
