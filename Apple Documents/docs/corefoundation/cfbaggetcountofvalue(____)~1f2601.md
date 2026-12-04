---
title: "CFBagGetCountOfValue(_:_:)"
path: /documentation/corefoundation/cfbaggetcountofvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbaggetcountofvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagGetCountOfValue(_:_:)

*Function*

Returns the number of times a value occurs in a bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagGetCountOfValue(_ theBag: CFBag!, _ value: UnsafeRawPointer!) -> CFIndex
```

## Parameters

- `theBag`: The bag to examine.
- `value`: The value for which to find matches in `theBag`. The equal callback provided when `theBag` was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, ==) is used. If `value`, or any other value in `theBag`, is not understood by the equal callback, the behavior is undefined.

## Return Value

The number of times `value` occurs in `theBag`.

## See Also

### Examining a Bag

- [`CFBagContainsValue(_:_:)`](cfbagcontainsvalue(____)~6ba374.md) — Reports whether or not a value is in a bag.
- [`CFBagGetCount(_:)`](cfbaggetcount(__)~5765c1.md) — Returns the number of values currently in a bag.
- [`CFBagGetValue(_:_:)`](cfbaggetvalue(____)~614318.md) — Returns a requested value from a bag.
- [`CFBagGetValueIfPresent(_:_:_:)`](cfbaggetvalueifpresent(______)~00c72b.md) — Reports whether or not a value is in a bag, and returns that value indirectly if it exists.
- [`CFBagGetValues(_:_:)`](cfbaggetvalues(____)~b0eac2.md) — Fills a buffer with values from a bag.
