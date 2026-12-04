---
title: "CFSetReplaceValue(_:_:)"
path: /documentation/corefoundation/cfsetreplacevalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetreplacevalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetReplaceValue(_:_:)

*Function*

Replaces a value in a CFMutableSet object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetReplaceValue(_ theSet: CFMutableSet!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theSet`: The set to modify.
- `value`: The value to replace in `theSet`. If this value does not already exist in `theSet`, the function does nothing. You may pass the value itself instead of a pointer if it is pointer-size or less. The equal callback provided when `theSet` was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, ==) is used. If `value`, or any other value in `theSet`, is not understood by the equal callback, the behavior is undefined.

## See Also

### CFMutableSet Miscellaneous Functions

- [`CFSetAddValue(_:_:)`](cfsetaddvalue(____)~969c87.md) — Adds a value to a CFMutableSet object.
- [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) — Creates an empty CFMutableSet object.
- [`CFSetCreateMutableCopy(_:_:_:)`](cfsetcreatemutablecopy(______)~5760d3.md) — Creates a new mutable set with the values from another set.
- [`CFSetRemoveAllValues(_:)`](cfsetremoveallvalues(__)~424ba1.md) — Removes all values from a CFMutableSet object.
- [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) — Removes a value from a CFMutableSet object.
- [`CFSetSetValue(_:_:)`](cfsetsetvalue(____)~2cf136.md) — Sets a value in a CFMutableSet object.
