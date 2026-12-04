---
title: "CFBagGetCount(_:)"
path: /documentation/corefoundation/cfbaggetcount(_:)
url: https://developer.apple.com/documentation/corefoundation/cfbaggetcount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagGetCount(_:)

*Function*

Returns the number of values currently in a bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFBagGetCount(_ theBag: CFBag!) -> CFIndex
```

## Parameters

- `theBag`: The bag to examine.

## Return Value

The number of values in `theBag`.

## See Also

### Examining a Bag

- [`CFBagContainsValue(_:_:)`](cfbagcontainsvalue(____)~6ba374.md) — Reports whether or not a value is in a bag.
- [`CFBagGetCountOfValue(_:_:)`](cfbaggetcountofvalue(____)~1f2601.md) — Returns the number of times a value occurs in a bag.
- [`CFBagGetValue(_:_:)`](cfbaggetvalue(____)~614318.md) — Returns a requested value from a bag.
- [`CFBagGetValueIfPresent(_:_:_:)`](cfbaggetvalueifpresent(______)~00c72b.md) — Reports whether or not a value is in a bag, and returns that value indirectly if it exists.
- [`CFBagGetValues(_:_:)`](cfbaggetvalues(____)~b0eac2.md) — Fills a buffer with values from a bag.
