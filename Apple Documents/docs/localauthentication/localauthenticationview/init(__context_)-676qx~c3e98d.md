---
title: "init(_:context:)"
path: /documentation/localauthentication/localauthenticationview/init(_:context:)-676qx
url: https://developer.apple.com/documentation/localauthentication/localauthenticationview/init(_:context:)-676qx
kind: init
module: LocalAuthentication
platforms: "macOS 13.0+"
---

# init(_:context:)

*Initializer*

Creates a local authentication view with a localizable title and required context.

**Availability:** macOS 13.0+

```swift
@MainActor @preconcurrency init(_ titleKey: LocalizedStringKey, context: LAContext) where Label == Text
```

## Parameters

- `titleKey`: A localized title that displays below the authentication view.
- `context`: A context used to evaluate authentication policies.

## See Also

### Authenticating with a context you supply

- [`init(_:context:)`](init(__context_)-9xeoo~c5a2da.md) — Creates a local authentication view with a required context.
- [`init(context:label:)`](init(context_label_)~c819be.md) — Creates a local authentication view with a label and required context.
