---
title: "init(_:including:)"
path: /documentation/foundation/attributedstring/init(_:including:)-6u3ho
url: https://developer.apple.com/documentation/foundation/attributedstring/init(_:including:)-6u3ho
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:including:)

*Initializer*

Creates an attributed string from another attributed string, including an attribute scope.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S, T>(_ other: T, including scope: S.Type) where S : AttributeScope, T : AttributedStringProtocol
```

## Parameters

- `other`: An attributed string or attributed substring.
- `scope`: An attribute scope to associate with the attributed string.

## See Also

### Creating a Duplicate Attributed String

- [`init(_:including:)`](init(__including_)-9ejyj~44f694.md) — Creates an attributed string from another attributed string, including an attribute scope that a key path identifies.
