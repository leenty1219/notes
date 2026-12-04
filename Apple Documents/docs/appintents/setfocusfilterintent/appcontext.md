---
title: "appContext"
path: /documentation/appintents/setfocusfilterintent/appcontext
url: https://developer.apple.com/documentation/appintents/setfocusfilterintent/appcontext
kind: property
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# appContext

*Instance Property*

An app context that is associated with the focus configuration. The system will retrieve this app context and adapt the system behavior based on the context provided.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
var appContext: FocusFilterAppContext { get }
```

## Default Implementations

### SetFocusFilterIntent Implementations

- [`appContext`](appcontext-72yyc.md) — An app context that is associated with the focus configuration. The system will retrieve this app context and adapt the system behavior based on the context provided.

## See Also

### Configuring app context for the Focus

- [`invalidateFocusFilterAppContext()`](invalidatefocusfilterappcontext().md)
