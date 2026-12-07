---
title: "init(containerClassDescription:containerSpecifier:key:start:end:)"
path: /documentation/foundation/nsrangespecifier/init(containerclassdescription:containerspecifier:key:start:end:)
url: https://developer.apple.com/documentation/foundation/nsrangespecifier/init(containerclassdescription:containerspecifier:key:start:end:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerClassDescription:containerSpecifier:key:start:end:)

*Initializer*

Returns a range specifier initialized with the given properties.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(containerClassDescription classDesc: NSScriptClassDescription, containerSpecifier container: NSScriptObjectSpecifier?, key property: String, start startSpec: NSScriptObjectSpecifier?, end endSpec: NSScriptObjectSpecifier?)
```

## Parameters

- `classDesc`: The class description.
- `container`: The container.
- `property`: The property.
- `startSpec`: The object specifier representing the first object of the range.
- `endSpec`: The object specifier representing the last object of the range.

## Return Value

A range specifier initialized with the given properties.

## Discussion

Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](../nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) method and initializes the instance with the object specifiers representing the starting element, `startSpec`, and the ending element, `endSpec`, of a range of elements in the container.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
