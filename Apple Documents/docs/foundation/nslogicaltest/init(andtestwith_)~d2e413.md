---
title: "init(andTestWith:)"
path: /documentation/foundation/nslogicaltest/init(andtestwith:)
url: https://developer.apple.com/documentation/foundation/nslogicaltest/init(andtestwith:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(andTestWith:)

*Initializer*

Returns an `NSLogicalTest` object initialized to perform an `AND` operation with the `NSSpecifierTest` objects in a given array.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(andTestWith subTests: [NSSpecifierTest])
```

## Parameters

- `subTests`: An array of `NSSpecifierTest` objects representing Boolean expressions.

## Return Value

An `NSLogicalTest` object initialized to perform an `AND` operation with the `NSSpecifierTest` objects in `subTests`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Initializing a logical test

- [`init(notTestWith:)`](init(nottestwith_)~c54128.md) — Returns an `NSLogicalTest` object initialized to perform a `NOT` operation on the given `NSScriptWhoseTest` object.
- [`init(orTestWith:)`](init(ortestwith_)~6bd194.md) — Returns an `NSLogicalTest` object initialized to perform an `OR` operation with the `NSSpecifierTest` objects in a given array.
