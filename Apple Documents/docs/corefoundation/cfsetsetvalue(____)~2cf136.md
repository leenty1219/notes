---
title: "CFSetSetValue(_:_:)"
path: /documentation/corefoundation/cfsetsetvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfsetsetvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetSetValue(_:_:)

*Function*

Sets a value in a CFMutableSet object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFSetSetValue(_ theSet: CFMutableSet!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theSet`: The set to modify.
- `value`: The value to be set in `theSet`. If this value already exists in `theSet`, it is replaced. You may pass the value itself instead of a pointer to it if the value is pointer-size or less. If `theSet` is fixed-size and setting the value would increase its size beyond its capacity, the behavior is undefined.

## Discussion

Depending on the implementation of the equal callback specified when creating `theSet`, the value that is replaced by `value` may not have the same pointer equality.

## See Also

### CFMutableSet Miscellaneous Functions

- [`CFSetAddValue(_:_:)`](cfsetaddvalue(____)~969c87.md) — Adds a value to a CFMutableSet object.
- [`CFSetCreateMutable(_:_:_:)`](cfsetcreatemutable(______)~f0f53a.md) — Creates an empty CFMutableSet object.
- [`CFSetCreateMutableCopy(_:_:_:)`](cfsetcreatemutablecopy(______)~5760d3.md) — Creates a new mutable set with the values from another set.
- [`CFSetRemoveAllValues(_:)`](cfsetremoveallvalues(__)~424ba1.md) — Removes all values from a CFMutableSet object.
- [`CFSetRemoveValue(_:_:)`](cfsetremovevalue(____)~33a27b.md) — Removes a value from a CFMutableSet object.
- [`CFSetReplaceValue(_:_:)`](cfsetreplacevalue(____)~b5ce9c.md) — Replaces a value in a CFMutableSet object.
