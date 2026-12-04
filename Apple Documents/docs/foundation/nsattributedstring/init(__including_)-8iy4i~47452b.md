---
title: "init(_:including:)"
path: /documentation/foundation/nsattributedstring/init(_:including:)-8iy4i
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(_:including:)-8iy4i
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:including:)

*Initializer*

Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
convenience init<S>(_ attrStr: AttributedString, including scope: KeyPath<AttributeScopes, S.Type>) throws where S : AttributeScope
```

## Parameters

- `attrStr`: The value-type attributed string that provides the text and attributes of the new object.
- `scope`: A key path that identifies the attribute scope of the attributes in `attrStr`. This can be a nested scope that contains several scopes.

## See Also

### Creating a formatted string

- [`init(_:)`](init(__)~00a2b9.md) — Creates a reference-type attributed string from the specified value-type attributed string.
- [`init(_:including:)`](init(__including_)-9gogq~9a4a60.md) — Creates a reference-type attributed string from the specified value-type attributed string, including an attribute scope.
