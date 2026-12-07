---
title: "init(containerClassDescription:containerSpecifier:key:test:)"
path: /documentation/foundation/nswhosespecifier/init(containerclassdescription:containerspecifier:key:test:)
url: https://developer.apple.com/documentation/foundation/nswhosespecifier/init(containerclassdescription:containerspecifier:key:test:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerClassDescription:containerSpecifier:key:test:)

*Initializer*

Returns an `NSWhoseSpecifier` object initialized with the given attributes.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(containerClassDescription classDesc: NSScriptClassDescription, containerSpecifier container: NSScriptObjectSpecifier?, key property: String, test: NSScriptWhoseTest)
```

## Parameters

- `classDesc`: Class description for the receiver’s container object.
- `container`: An object specifier for the receiver’s container object.
- `property`: The key for the property for which to test.
- `test`: The test condition.

## Return Value

An `NSWhoseSpecifier` object initialized with the given attributes.

## Discussion

Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](../nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) and sets the whose test condition to `test`.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
