---
title: "init(context:label:)"
path: /documentation/localauthentication/localauthenticationview/init(context:label:)
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(context:label:)
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(context:label:)

*Initializer*

Creates a local authentication view with a label and required context.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init(context: LAContext, @ViewBuilder label: () -> Label)
```

## Parameters

- `context`: A context used to evaluate authentication policies.
- `label`: A label that displays below the authentication view.

## See Also

### Authenticating with a context you supply

- [`init(_:context:)`](init(__context_)-9xeoo~c5a2da.md) — Creates a local authentication view with a required context.
- [`init(_:context:)`](init(__context_)-676qx~c3e98d.md) — Creates a local authentication view with a localizable title and required context.
