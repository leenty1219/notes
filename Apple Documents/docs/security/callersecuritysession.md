---
title: "callerSecuritySession"
path: /documentation/security/callersecuritysession
url: https://developer.apple.com/documentation/security/callersecuritysession
kind: var
module: Security
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# callerSecuritySession

*Global Variable*

A value that is a placeholder for the caller’s session.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var callerSecuritySession: SecuritySessionId { get }
```

## Discussion

When you provide this value as the `session` input to the [`SessionGetInfo(_:_:_:)`](sessiongetinfo(______)~3c4ef5.md) function, the function will return the actual session ID via the `sessionId` output.
