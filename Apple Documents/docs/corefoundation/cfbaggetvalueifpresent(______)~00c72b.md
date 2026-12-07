---
title: "CFBagGetValueIfPresent(_:_:_:)"
path: /documentation/corefoundation/cfbaggetvalueifpresent(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbaggetvalueifpresent(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagGetValueIfPresent(_:_:_:)

*Function*

Reports whether or not a value is in a bag, and returns that value indirectly if it exists.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagGetValueIfPresent(_ theBag: CFBag!, _ candidate: UnsafeRawPointer!, _ value: UnsafeMutablePointer<UnsafeRawPointer?>!) -> Bool
```

## Parameters

- `theBag`: The bag to be searched.
- `candidate`: The value for which to find matches in `theBag`. The equal callback provided when `theBag` was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, ==) is used. If `candidate`, or any other value in `theBag`, is not understood by the equal callback, the behavior is undefined.
- `value`: A pointer to a value object. Set to the matching value if it exists in the bag, otherwise `NULL`. If the value is a Core Foundation object, ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Return Value

`true` if `value` is present in `theBag`, otherwise `false`.

## Discussion

Depending on the implementation of the equal callback specified when creating `theBag`, the value returned in `value` may not have the same pointer equality as `candidate`.

## See Also

### Examining a Bag

- [`CFBagContainsValue(_:_:)`](cfbagcontainsvalue(____)~6ba374.md) — Reports whether or not a value is in a bag.
- [`CFBagGetCount(_:)`](cfbaggetcount(__)~5765c1.md) — Returns the number of values currently in a bag.
- [`CFBagGetCountOfValue(_:_:)`](cfbaggetcountofvalue(____)~1f2601.md) — Returns the number of times a value occurs in a bag.
- [`CFBagGetValue(_:_:)`](cfbaggetvalue(____)~614318.md) — Returns a requested value from a bag.
- [`CFBagGetValues(_:_:)`](cfbaggetvalues(____)~b0eac2.md) — Fills a buffer with values from a bag.
