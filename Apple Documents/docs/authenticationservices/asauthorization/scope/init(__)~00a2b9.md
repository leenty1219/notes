---
title: "init(_:)"
path: /documentation/authenticationservices/asauthorization/scope/init(_:)
url: https://developer.apple.com/documentation/authenticationservices/asauthorization/scope/init(_:)
kind: init
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(_:)

*Initializer*

Creates a scope from the given string.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(_ rawValue: String)
```

## Parameters

- `rawValue`: The name of the scope.

## Discussion

Typically you use one of the predefined scopes, like [`email`](email.md), instead of initializing one from a string.

## See Also

### Creating a Scope

- [`init(rawValue:)`](init(rawvalue_)~856649.md) — Creates a scope from the given string.
