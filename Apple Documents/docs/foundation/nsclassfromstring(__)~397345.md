---
title: "NSClassFromString(_:)"
path: /documentation/foundation/nsclassfromstring(_:)
url: https://developer.apple.com/documentation/foundation/nsclassfromstring(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSClassFromString(_:)

*Function*

Obtains a class by name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSClassFromString(_ aClassName: String) -> AnyClass?
```

## Parameters

- `aClassName`: The name of a class.

## Return Value

The class object named by `aClassName`, or `nil` if no class by that name is currently loaded. If `aClassName` is `nil`, returns `nil`.

## See Also

### Type Lookup

- [`NSStringFromClass(_:)`](nsstringfromclass(__)~6685b7.md) — Returns the name of a class as a string.
- [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) — Returns the selector with a given name.
- [`NSStringFromSelector(_:)`](nsstringfromselector(__)~9e2b31.md) — Returns a string representation of a given selector.
- [`NSStringFromProtocol(_:)`](nsstringfromprotocol(__)~5d67a7.md) — Returns the name of a protocol as a string.
- [`NSProtocolFromString(_:)`](nsprotocolfromstring(__)~807096.md) — Returns a the protocol with a given name.
