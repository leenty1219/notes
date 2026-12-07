---
title: "AuthorizationSessionId"
path: /documentation/security/authorizationsessionid
url: https://developer.apple.com/documentation/security/authorizationsessionid
kind: typealias
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AuthorizationSessionId

*Type Alias*

A unique value for an authorization session, provided by the authorization engine.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
typedef void * AuthorizationSessionId;
```

## Discussion

Use the [`GetSessionId`](authorizationcallbacks/getsessionid.md) function to retrieve the authorization session ID.
