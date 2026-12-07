---
title: "init(_:including:)"
path: /documentation/foundation/attributedstring/init(_:including:)-puv0
url: https://developer.apple.com/documentation/foundation/attributedstring/init(_:including:)-puv0
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:including:)

*Initializer*

Creates a value-type attributed string from a reference type, including an attribute scope that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S>(_ nsStr: NSAttributedString, including scope: KeyPath<AttributeScopes, S.Type>) throws where S : AttributeScope
```

## Parameters

- `nsStr`: The [`NSAttributedString`](../nsattributedstring.md) to convert.
- `scope`: A key path that identifies the attribute scope of the attributes in `nsStr`. This can be a nested scope that contains several scopes.

## Discussion

This initializer only collects attributes from `nsStr` that exist in the provided scope. The resulting attributed string omits any keys in `nsStr` that don’t exist in `scope`.

## See Also

### Creating an Attributed String from a Reference Type

- [`init(_:including:)`](init(__including_)-9no47~dd4bd9.md) — Creates a value-type attributed string from a reference type, including an attribute scope.
- [`init(_:)`](init(__)-1fru0~6d5309.md) — Creates a value-type attributed string from a reference type.
