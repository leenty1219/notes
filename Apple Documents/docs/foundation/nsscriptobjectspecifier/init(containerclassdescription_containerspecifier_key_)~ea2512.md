---
title: "init(containerClassDescription:containerSpecifier:key:)"
path: /documentation/foundation/nsscriptobjectspecifier/init(containerclassdescription:containerspecifier:key:)
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/init(containerclassdescription:containerspecifier:key:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerClassDescription:containerSpecifier:key:)

*Initializer*

Returns an `NSScriptObjectSpecifier` object initialized with the given attributes.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(containerClassDescription classDesc: NSScriptClassDescription, containerSpecifier container: NSScriptObjectSpecifier?, key property: String)
```

## Return Value

An `NSScriptObjectSpecifier` object initialized with container specifier `specifier`, key `key`, and the class description of the object specifier `classDescription`, derived from the value of the specifier’s key.

## Discussion

You should never pass `nil` for the value of `classDescription`. The receiver’s child reference is set to `nil`.

This is the designated initializer for `NSScriptObjectSpecifier`.

## See Also

### Initializing an object specifier

- [`init(containerSpecifier:key:)`](init(containerspecifier_key_)~40d285.md) — Returns an `NSScriptObjectSpecifier` object initialized with a given container specifier  and key.
