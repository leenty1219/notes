---
title: "init(_:context:)"
path: /documentation/localauthentication/localauthenticationview/init(_:context:)-7ejbu
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(_:context:)-7ejbu
kind: init
module: LocalAuthentication
platforms: "macOS 26.0+"
---

# init(_:context:)

*Initializer*

Creates a new view and pairs it with the specified authentication context.

**Availability:** macOS 26.0+

```swift
@MainActor @preconcurrency init(_ title: LocalizedStringResource, context: LAContext) where Label == Text
```

## Parameters

- `title`: Title shown below the authentication view.
- `context`: `LAContext`  instance to control the authentication.

## Discussion

The authentication is controlled using the provided authentication context. When `evaluatePolicy` or `evaluateAccessControl` is called on this context, the UI will be presented using this view rather than using the standard authentication alert.
