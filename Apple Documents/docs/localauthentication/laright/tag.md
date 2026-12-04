---
title: "tag"
path: /documentation/localauthentication/laright/tag
url: https://developer.apple.com/documentation/localauthentication/laright/tag
kind: property
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# tag

*Instance Property*

An integer you use to identify a right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
var tag: Int { get set }
```

## See Also

### Authorizing a right

- [`init()`](init().md) — Creates a right using the default authorization requirements.
- [`init(requirement:)`](init(requirement_)~87e2ff.md) — Creates a right with the authentication requirements you supply.
- [`authorize(localizedReason:completion:)`](authorize(localizedreason_completion_)~9da47d.md) — Performs an authorization on the right.
- [`authorize(localizedReason:in:completion:)`](authorize(localizedreason_in_completion_)~32b34b.md) — Performs an authorization on the right with a window context you supply.
