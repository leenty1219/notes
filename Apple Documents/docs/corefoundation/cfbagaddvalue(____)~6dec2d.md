---
title: "CFBagAddValue(_:_:)"
path: /documentation/corefoundation/cfbagaddvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbagaddvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagAddValue(_:_:)

*Function*

Adds a value to a mutable bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagAddValue(_ theBag: CFMutableBag!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theBag`: The bag to which `value` is added.
- `value`: A CFType object or a pointer value to add to `theBag` (or the value itself, if it fits into the size of a pointer).

## Discussion

The `value` parameter is retained by `theBag` using the retain callback provided when `theBag` was created. If `value` is not of the type expected by the retain callback, the behavior is undefined. If `value` already exists in the collection, it is simply retained again—no memory is allocated for the added value. Use a CFSet object if you don’t want duplicate values in your collection.

## See Also

### Modifying a Mutable Bag

- [`CFBagRemoveAllValues(_:)`](cfbagremoveallvalues(__)~000bf9.md) — Removes all values from a mutable bag.
- [`CFBagRemoveValue(_:_:)`](cfbagremovevalue(____)~3e9a6a.md) — Removes a value from a mutable bag.
- [`CFBagReplaceValue(_:_:)`](cfbagreplacevalue(____)~65b4ee.md) — Replaces a value in a mutable bag.
- [`CFBagSetValue(_:_:)`](cfbagsetvalue(____)~f3e797.md) — Sets a value in a mutable bag.
