---
title: "init(orTestWith:)"
path: /documentation/foundation/nslogicaltest/init(ortestwith:)
url: https://developer.apple.com/documentation/foundation/nslogicaltest/init(ortestwith:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(orTestWith:)

*Initializer*

Returns an `NSLogicalTest` object initialized to perform an `OR` operation with the `NSSpecifierTest` objects in a given array.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(orTestWith subTests: [NSSpecifierTest])
```

## Parameters

- `subTests`: An array of `NSSpecifierTest` objects representing Boolean expressions.

## Return Value

An `NSLogicalTest` object initialized to perform an `OR` operation with the `NSSpecifierTest` objects in `subTests`.

## See Also

### Initializing a logical test

- [`init(andTestWith:)`](init(andtestwith_)~d2e413.md) — Returns an `NSLogicalTest` object initialized to perform an `AND` operation with the `NSSpecifierTest` objects in a given array.
- [`init(notTestWith:)`](init(nottestwith_)~c54128.md) — Returns an `NSLogicalTest` object initialized to perform a `NOT` operation on the given `NSScriptWhoseTest` object.
