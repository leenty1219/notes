---
title: "init(_:context:)"
path: /documentation/localauthentication/localauthenticationview/init(_:context:)-9xeoo
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(_:context:)-9xeoo
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(_:context:)

*Initializer*

Creates a local authentication view with a required context.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init<S>(_ title: S, context: LAContext) where Label == Text, S : StringProtocol
```

## Parameters

- `title`: A title that displays below the authentication view.
- `context`: A context used to evaluate authentication policies.

## See Also

### Authenticating with a context you supply

- [`init(context:label:)`](init(context_label_)~c819be.md) — Creates a local authentication view with a label and required context.
- [`init(_:context:)`](init(__context_)-676qx~c3e98d.md) — Creates a local authentication view with a localizable title and required context.
