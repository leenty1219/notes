---
title: "NSProtocolFromString(_:)"
path: /documentation/foundation/nsprotocolfromstring(_:)
url: https://developer.apple.com/documentation/foundation/nsprotocolfromstring(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSProtocolFromString(_:)

*Function*

Returns a the protocol with a given name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSProtocolFromString(_ namestr: String) -> Protocol?
```

## Parameters

- `namestr`: The name of a protocol.

## Return Value

The protocol object named by `namestr`, or `nil` if no protocol by that name is currently loaded. If `namestr` is `nil`, returns `nil`.

## See Also

### Type Lookup

- [`NSClassFromString(_:)`](nsclassfromstring(__)~397345.md) — Obtains a class by name.
- [`NSStringFromClass(_:)`](nsstringfromclass(__)~6685b7.md) — Returns the name of a class as a string.
- [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) — Returns the selector with a given name.
- [`NSStringFromSelector(_:)`](nsstringfromselector(__)~9e2b31.md) — Returns a string representation of a given selector.
- [`NSStringFromProtocol(_:)`](nsstringfromprotocol(__)~5d67a7.md) — Returns the name of a protocol as a string.
