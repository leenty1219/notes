---
title: "init(_:including:)"
path: /documentation/foundation/attributedstring/init(_:including:)-9ejyj
url: https://developer.apple.com/documentation/foundation/attributedstring/init(_:including:)-9ejyj
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:including:)

*Initializer*

Creates an attributed string from another attributed string, including an attribute scope that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S, T>(_ other: T, including scope: KeyPath<AttributeScopes, S.Type>) where S : AttributeScope, T : AttributedStringProtocol
```

## Parameters

- `other`: An attributed string or attributed substring.
- `scope`: An [`AttributeScopes`](../attributescopes.md) key path that identifies an attribute scope to associate with the attributed string.

## See Also

### Creating a Duplicate Attributed String

- [`init(_:including:)`](init(__including_)-6u3ho~53f6fc.md) — Creates an attributed string from another attributed string, including an attribute scope.
