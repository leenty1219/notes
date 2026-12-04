---
title: "init(requirement:)"
path: /documentation/localauthentication/laright/init(requirement:)
url: https://developer.apple.com/documentation/localauthentication/laright/init(requirement:)
kind: init
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# init(requirement:)

*Initializer*

Creates a right with the authentication requirements you supply.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
init(requirement: LAAuthenticationRequirement)
```

## See Also

### Authorizing a right

- [`init()`](init().md) — Creates a right using the default authorization requirements.
- [`tag`](tag.md) — An integer you use to identify a right.
- [`authorize(localizedReason:completion:)`](authorize(localizedreason_completion_)~9da47d.md) — Performs an authorization on the right.
- [`authorize(localizedReason:in:completion:)`](authorize(localizedreason_in_completion_)~32b34b.md) — Performs an authorization on the right with a window context you supply.
