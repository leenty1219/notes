---
title: "init(notTestWith:)"
path: /documentation/foundation/nslogicaltest/init(nottestwith:)
url: https://developer.apple.com/documentation/foundation/nslogicaltest/init(nottestwith:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(notTestWith:)

*Initializer*

Returns an `NSLogicalTest` object initialized to perform a `NOT` operation on the given `NSScriptWhoseTest` object.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(notTestWith subTest: NSScriptWhoseTest)
```

## Parameters

- `subTest`: The `NSScriptWhoseTest` object to invert.

## Return Value

An `NSLogicalTest` object initialized to perform a `NOT` operation on `subTest`.

## See Also

### Initializing a logical test

- [`init(andTestWith:)`](init(andtestwith_)~d2e413.md) — Returns an `NSLogicalTest` object initialized to perform an `AND` operation with the `NSSpecifierTest` objects in a given array.
- [`init(orTestWith:)`](init(ortestwith_)~6bd194.md) — Returns an `NSLogicalTest` object initialized to perform an `OR` operation with the `NSSpecifierTest` objects in a given array.
