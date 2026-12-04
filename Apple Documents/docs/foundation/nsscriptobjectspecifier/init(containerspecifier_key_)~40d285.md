---
title: "init(containerSpecifier:key:)"
path: /documentation/foundation/nsscriptobjectspecifier/init(containerspecifier:key:)
url: https://developer.apple.com/documentation/foundation/nsscriptobjectspecifier/init(containerspecifier:key:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerSpecifier:key:)

*Initializer*

Returns an `NSScriptObjectSpecifier` object initialized with a given container specifier  and key.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
convenience init(containerSpecifier container: NSScriptObjectSpecifier, key property: String)
```

## Return Value

An `NSScriptObjectSpecifier` object  initialized with container specifier `specifier` and key `key`.

## Discussion

The class description of the container is set automatically.

## See Also

### Initializing an object specifier

- [`init(containerClassDescription:containerSpecifier:key:)`](init(containerclassdescription_containerspecifier_key_)~ea2512.md) — Returns an `NSScriptObjectSpecifier` object initialized with the given attributes.
