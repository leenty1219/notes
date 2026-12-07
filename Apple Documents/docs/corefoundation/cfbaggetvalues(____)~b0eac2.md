---
title: "CFBagGetValues(_:_:)"
path: /documentation/corefoundation/cfbaggetvalues(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfbaggetvalues(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagGetValues(_:_:)

*Function*

Fills a buffer with values from a bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagGetValues(_ theBag: CFBag!, _ values: UnsafeMutablePointer<UnsafeRawPointer?>!)
```

## Parameters

- `theBag`: The bag to examine.
- `values`: A C array of pointer-sized values to be filled with values from `theBag`. The value must be a valid C array of the appropriate type and size (that is, a size equal to the count of `theBag`).

## See Also

### Examining a Bag

- [`CFBagContainsValue(_:_:)`](cfbagcontainsvalue(____)~6ba374.md) — Reports whether or not a value is in a bag.
- [`CFBagGetCount(_:)`](cfbaggetcount(__)~5765c1.md) — Returns the number of values currently in a bag.
- [`CFBagGetCountOfValue(_:_:)`](cfbaggetcountofvalue(____)~1f2601.md) — Returns the number of times a value occurs in a bag.
- [`CFBagGetValue(_:_:)`](cfbaggetvalue(____)~614318.md) — Returns a requested value from a bag.
- [`CFBagGetValueIfPresent(_:_:_:)`](cfbaggetvalueifpresent(______)~00c72b.md) — Reports whether or not a value is in a bag, and returns that value indirectly if it exists.
