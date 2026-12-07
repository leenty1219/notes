---
title: "CFBagContainsValue(_:_:)"
path: /documentation/corefoundation/cfbagcontainsvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbagcontainsvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagContainsValue(_:_:)

*Function*

Reports whether or not a value is in a bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagContainsValue(_ theBag: CFBag!, _ value: UnsafeRawPointer!) -> Bool
```

## Parameters

- `theBag`: The bag to examine.
- `value`: The value to match in `theBag`. The equal callback provided when `theBag` was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, ==) is used. If `value`, or any other value in `theBag`, is not understood by the equal callback, the behavior is undefined.

## Return Value

`true` if `value` is contained in `theBag`, otherwise `false`.

## See Also

### Examining a Bag

- [`CFBagGetCount(_:)`](cfbaggetcount(__)~5765c1.md) — Returns the number of values currently in a bag.
- [`CFBagGetCountOfValue(_:_:)`](cfbaggetcountofvalue(____)~1f2601.md) — Returns the number of times a value occurs in a bag.
- [`CFBagGetValue(_:_:)`](cfbaggetvalue(____)~614318.md) — Returns a requested value from a bag.
- [`CFBagGetValueIfPresent(_:_:_:)`](cfbaggetvalueifpresent(______)~00c72b.md) — Reports whether or not a value is in a bag, and returns that value indirectly if it exists.
- [`CFBagGetValues(_:_:)`](cfbaggetvalues(____)~b0eac2.md) — Fills a buffer with values from a bag.
