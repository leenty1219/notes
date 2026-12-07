---
title: "init(_:)"
path: /documentation/foundation/attributedstring/init(_:)-1fru0
url: https://developer.apple.com/documentation/foundation/attributedstring/init(_:)-1fru0
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:)

*Initializer*

Creates a value-type attributed string from a reference type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init(_ nsStr: NSAttributedString)
```

## Parameters

- `nsStr`: The [`NSAttributedString`](../nsattributedstring.md) to convert.

## Discussion

This initializer includes all attribute scopes defined by the SDK, such as [`AttributeScopes.FoundationAttributes`](../attributescopes/foundationattributes.md), [`AttributeScopes.SwiftUIAttributes`](../attributescopes/swiftuiattributes.md), and [`AttributeScopes.AccessibilityAttributes`](../attributescopes/accessibilityattributes.md). To use third-party attribute scopes, use the initializers [`init(_:including:)`](init(__including_)-9no47~dd4bd9.md) or [`init(_:including:)`](init(__including_)-puv0~e6b2a3.md).

## See Also

### Creating an Attributed String from a Reference Type

- [`init(_:including:)`](init(__including_)-9no47~dd4bd9.md) — Creates a value-type attributed string from a reference type, including an attribute scope.
- [`init(_:including:)`](init(__including_)-puv0~e6b2a3.md) — Creates a value-type attributed string from a reference type, including an attribute scope that a key path identifies.
