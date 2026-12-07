---
title: "coerceValue(_:to:)"
path: /documentation/foundation/nsscriptcoercionhandler/coercevalue(_:to:)
url: https://developer.apple.com/documentation/foundation/nsscriptcoercionhandler/coercevalue(_:to:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# coerceValue(_:to:)

*Instance Method*

Returns an object of a given class representing a given value.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func coerceValue(_ value: Any, to toClass: AnyClass) -> Any?
```

## Parameters

- `value`: The value to coerce.
- `toClass`: The class with which to represent `value`.

## Return Value

An object of the class `toClass` representing the value specified by `value`. Returns `nil` if an error occurs.

## See Also

### Working with handlers

- [`registerCoercer(_:selector:toConvertFrom:to:)`](registercoercer(__selector_toconvertfrom_to_)~f288a2.md) — Registers a given object (typically a class) to handle coercions (conversions) from one given class to another.
