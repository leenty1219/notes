---
title: "CFSetAddValue(_:_:)"
path: /documentation/corefoundation/cfsetaddvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetaddvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetAddValue(_:_:)

*Function*

Adds a value to a CFMutableSet object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetAddValue(_ theSet: CFMutableSet!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theSet`: The set to modify.
- `value`: A CFType object or a pointer value to add to `theSet` (or the value itself, if it fits into the size of a pointer).

  `value` is retained by `theSet` using the retain callback provided when `theSet` was created. If `value` is not of the type expected by the retain callback, the behavior is undefined. If `value` already exists in the collection, this function returns without doing anything.

## See Also

### CFMutableSet Miscellaneous Functions

- [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) — Creates an empty CFMutableSet object.
- [`CFSetCreateMutableCopy(_:_:_:)`](cfsetcreatemutablecopy(______)~5760d3.md) — Creates a new mutable set with the values from another set.
- [`CFSetRemoveAllValues(_:)`](cfsetremoveallvalues(__)~424ba1.md) — Removes all values from a CFMutableSet object.
- [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) — Removes a value from a CFMutableSet object.
- [`CFSetReplaceValue(_:_:)`](cfsetreplacevalue(____)~b5ce9c.md) — Replaces a value in a CFMutableSet object.
- [`CFSetSetValue(_:_:)`](cfsetsetvalue(____)~2cf136.md) — Sets a value in a CFMutableSet object.
