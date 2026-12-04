---
title: "interactionNotAllowed"
path: /documentation/localauthentication/lacontext/interactionnotallowed
url: https://developer.apple.com/documentation/localauthentication/lacontext/interactionnotallowed
kind: property
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+"
---

# interactionNotAllowed

*Instance Property*

A Boolean value indicating whether authentication can be interactive.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 4.0+

```swift
var interactionNotAllowed: Bool { get set }
```

## See Also

### Evaluating access controls

- [`evaluateAccessControl(_:operation:localizedReason:reply:)`](evaluateaccesscontrol(__operation_localizedreason_reply_)~17dcde.md) — Evaluates an access control for a given operation.
- [`LAAccessControlOperation`](../laaccesscontroloperation.md) — Operations to be evaluated for access control.
