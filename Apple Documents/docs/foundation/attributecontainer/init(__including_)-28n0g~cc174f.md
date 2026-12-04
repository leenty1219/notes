---
title: "init(_:including:)"
path: /documentation/foundation/attributecontainer/init(_:including:)-28n0g
url: https://developer.apple.com/documentation/foundation/attributecontainer/init(_:including:)-28n0g
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:including:)

*Initializer*

Creates an attribute container from a dictionary and an attribute scope that a key path identifies.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<S>(_ dictionary: [NSAttributedString.Key : Any], including scope: KeyPath<AttributeScopes, S.Type>) throws where S : AttributeScope
```

## Parameters

- `dictionary`: A dictionary of attribute keys and their values.
- `scope`: A key path that identifies the attribute scope of the dictionary keys. This can be a nested scope that contains several scopes.

## Discussion

This initializer only collects attributes from `dictionary` that exist in the provided scope. The resulting attribute container omits any keys in `dictionary` that don’t exist in `scope`.

## See Also

### Creating an Attribute Container

- [`init()`](init().md) — Creates an empty attribute container.
- [`init(_:including:)`](init(__including_)-2mw0o~6af128.md) — Creates an attribute container from a dictionary and an attribute scope.
- [`init(_:)`](init(__)~00a2b9.md) — Creates an attribute container from a dictionary, using default attribute scopes.
