---
title: "init(_:)"
path: /documentation/foundation/nsattributedstring/init(_:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(_:)
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a reference-type attributed string from the specified value-type attributed string.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
convenience init(_ attrStr: AttributedString)
```

## Parameters

- `attrStr`: The value type attributed string that provides the text and attributes of the new object.

## Discussion

This initializer includes all attribute scopes defined by the SDK, such as [`AttributeScopes.FoundationAttributes`](../attributescopes/foundationattributes.md), [`AttributeScopes.SwiftUIAttributes`](../attributescopes/swiftuiattributes.md), and [`AttributeScopes.AccessibilityAttributes`](../attributescopes/accessibilityattributes.md). To use third-party attribute scopes, use the initializers [`init(_:including:)`](init(__including_)-9gogq~9a4a60.md) or [`init(_:including:)`](init(__including_)-8iy4i~47452b.md).

## See Also

### Creating a formatted string

- [`init(_:including:)`](init(__including_)-9gogq~9a4a60.md) — Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope.
- [`init(_:including:)`](init(__including_)-8iy4i~47452b.md) — Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope that a key path identifies.
