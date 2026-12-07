---
title: "NSStringFromSelector(_:)"
path: /documentation/foundation/nsstringfromselector(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfromselector(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSStringFromSelector(_:)

*Function*

Returns a string representation of a given selector.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSStringFromSelector(_ aSelector: Selector) -> String
```

## Parameters

- `aSelector`: A selector.

## Return Value

A string representation of `aSelector`.

## See Also

### Type Lookup

- [`NSClassFromString(_:)`](nsclassfromstring(__)~397345.md) — Obtains a class by name.
- [`NSStringFromClass(_:)`](nsstringfromclass(__)~6685b7.md) — Returns the name of a class as a string.
- [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) — Returns the selector with a given name.
- [`NSStringFromProtocol(_:)`](nsstringfromprotocol(__)~5d67a7.md) — Returns the name of a protocol as a string.
- [`NSProtocolFromString(_:)`](nsprotocolfromstring(__)~807096.md) — Returns a the protocol with a given name.
