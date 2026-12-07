---
title: "NSSelectorFromString(_:)"
path: /documentation/foundation/nsselectorfromstring(_:)
url: https://developer.apple.com/documentation/foundation/nsselectorfromstring(_:)
kind: func
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSSelectorFromString(_:)

*Function*

Returns the selector with a given name.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func NSSelectorFromString(_ aSelectorName: String) -> Selector
```

## Parameters

- `aSelectorName`: A string of any length, with any characters, that represents the name of a selector.

## Return Value

The selector named by `aSelectorName`. If `aSelectorName` is `nil`, or cannot be converted to UTF-8 (this should be only due to insufficient memory), returns `(SEL)0`.

## Discussion

To make a selector, [`NSSelectorFromString(_:)`](nsselectorfromstring(__)~95ef63.md) passes a UTF-8 encoded character representation of `aSelectorName` to [`sel_registerName(_:)`](../objectivec/sel_registername(__)~e48e13.md) and returns the value returned by that function. Note, therefore, that if the selector does not exist it is registered and the newly-registered selector is returned.

Recall that a colon (”:”) is part of a method name; `setHeight` is not the same as `setHeight:`.

## See Also

### Type Lookup

- [`NSClassFromString(_:)`](nsclassfromstring(__)~397345.md) — Obtains a class by name.
- [`NSStringFromClass(_:)`](nsstringfromclass(__)~6685b7.md) — Returns the name of a class as a string.
- [`NSStringFromSelector(_:)`](nsstringfromselector(__)~9e2b31.md) — Returns a string representation of a given selector.
- [`NSStringFromProtocol(_:)`](nsstringfromprotocol(__)~5d67a7.md) — Returns the name of a protocol as a string.
- [`NSProtocolFromString(_:)`](nsprotocolfromstring(__)~807096.md) — Returns a the protocol with a given name.
