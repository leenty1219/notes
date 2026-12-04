---
title: "NSStringFromProtocol(_:)"
path: /documentation/foundation/nsstringfromprotocol(_:)
url: https://developer.apple.com/documentation/foundation/nsstringfromprotocol(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSStringFromProtocol(_:)

*Function*

Returns the name of a protocol as a string.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSStringFromProtocol(_ proto: Protocol) -> String
```

## Parameters

- `proto`: A protocol.

## Return Value

A string containing the name of `proto`.

## See Also

### Type Lookup

- [`NSClassFromString(_:)`](nsclassfromstring(__)~397345.md) — Obtains a class by name.
- [`NSStringFromClass(_:)`](nsstringfromclass(__)~6685b7.md) — Returns the name of a class as a string.
- [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) — Returns the selector with a given name.
- [`NSStringFromSelector(_:)`](nsstringfromselector(__)~9e2b31.md) — Returns a string representation of a given selector.
- [`NSProtocolFromString(_:)`](nsprotocolfromstring(__)~807096.md) — Returns a the protocol with a given name.
