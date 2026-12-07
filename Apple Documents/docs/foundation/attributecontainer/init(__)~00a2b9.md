---
title: "init(_:)"
path: /documentation/foundation/attributecontainer/init(_:)
url: https://developer.apple.com/documentation/foundation/attributecontainer/init(_:)
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates an attribute container from a dictionary, using default attribute scopes.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ dictionary: [NSAttributedString.Key : Any])
```

## Parameters

- `dictionary`: A dictionary of attribute keys and their values.

## Discussion

This initializer includes all attribute scopes defined by the SDK, such as [`AttributeScopes.FoundationAttributes`](../attributescopes/foundationattributes.md), [`AttributeScopes.SwiftUIAttributes`](../attributescopes/swiftuiattributes.md), and [`AttributeScopes.AccessibilityAttributes`](../attributescopes/accessibilityattributes.md). To use third-party attribute scopes, use the initializers [`init(_:including:)`](init(__including_)-2mw0o~6af128.md) and [`init(_:including:)`](init(__including_)-28n0g~cc174f.md).

## See Also

### Creating an Attribute Container

- [`init()`](init().md) — Creates an empty attribute container.
- [`init(_:including:)`](init(__including_)-2mw0o~6af128.md) — Creates an attribute container from a dictionary and an attribute scope.
- [`init(_:including:)`](init(__including_)-28n0g~cc174f.md) — Creates an attribute container from a dictionary and an attribute scope that a key path identifies.
