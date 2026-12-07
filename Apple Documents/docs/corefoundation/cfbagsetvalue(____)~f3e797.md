---
title: "CFBagSetValue(_:_:)"
path: /documentation/corefoundation/cfbagsetvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbagsetvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagSetValue(_:_:)

*Function*

Sets a value in a mutable bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagSetValue(_ theBag: CFMutableBag!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theBag`: The bag in which `value` is to be set.
- `value`: The value to be set in the collection. If this value already exists in `theBag`, it is replaced. You may pass the value itself instead of a pointer to it if the value is pointer-size or less. If `theBag` is fixed-size and the value is beyond its capacity, the behavior is undefined.

## Discussion

Depending on the implementation of the equal callback specified when creating `theBag`, the value that is replaced by `value` may not have the same pointer equality.

## See Also

### Modifying a Mutable Bag

- [`CFBagAddValue(_:_:)`](cfbagaddvalue(____)~6dec2d.md) — Adds a value to a mutable bag.
- [`CFBagRemoveAllValues(_:)`](cfbagremoveallvalues(__)~000bf9.md) — Removes all values from a mutable bag.
- [`CFBagRemoveValue(_:_:)`](cfbagremovevalue(____)~3e9a6a.md) — Removes a value from a mutable bag.
- [`CFBagReplaceValue(_:_:)`](cfbagreplacevalue(____)~65b4ee.md) — Replaces a value in a mutable bag.
