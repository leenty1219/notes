---
title: "CFBagRemoveValue(_:_:)"
path: /documentation/corefoundation/cfbagremovevalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbagremovevalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagRemoveValue(_:_:)

*Function*

Removes a value from a mutable bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagRemoveValue(_ theBag: CFMutableBag!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theBag`: The bag from which `value` is to be removed.
- `value`: The value to be removed from the collection.

## See Also

### Modifying a Mutable Bag

- [`CFBagAddValue(_:_:)`](cfbagaddvalue(____)~6dec2d.md) — Adds a value to a mutable bag.
- [`CFBagRemoveAllValues(_:)`](cfbagremoveallvalues(__)~000bf9.md) — Removes all values from a mutable bag.
- [`CFBagReplaceValue(_:_:)`](cfbagreplacevalue(____)~65b4ee.md) — Replaces a value in a mutable bag.
- [`CFBagSetValue(_:_:)`](cfbagsetvalue(____)~f3e797.md) — Sets a value in a mutable bag.
