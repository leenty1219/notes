---
title: "NSStringFromClass(_:)"
path: /documentation/foundation/nsstringfromclass(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfromclass(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSStringFromClass(_:)

*Function*

Returns the name of a class as a string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSStringFromClass(_ aClass: AnyClass) -> String
```

## Parameters

- `aClass`: A class.

## Return Value

A string containing the name of `aClass`. If `aClass` is `nil`, returns `nil`.

## See Also

### Type Lookup

- [`NSClassFromString(_:)`](nsclassfromstring(__)~397345.md) — Obtains a class by name.
- [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) — Returns the selector with a given name.
- [`NSStringFromSelector(_:)`](nsstringfromselector(__)~9e2b31.md) — Returns a string representation of a given selector.
- [`NSStringFromProtocol(_:)`](nsstringfromprotocol(__)~5d67a7.md) — Returns the name of a protocol as a string.
- [`NSProtocolFromString(_:)`](nsprotocolfromstring(__)~807096.md) — Returns a the protocol with a given name.
