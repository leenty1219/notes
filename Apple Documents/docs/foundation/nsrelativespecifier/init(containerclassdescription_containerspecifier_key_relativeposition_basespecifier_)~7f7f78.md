---
title: "init(containerClassDescription:containerSpecifier:key:relativePosition:baseSpecifier:)"
path: /documentation/foundation/nsrelativespecifier/init(containerclassdescription:containerspecifier:key:relativeposition:basespecifier:)
url: https://developer.apple.com/documentation/foundation/nsrelativespecifier/init(containerclassdescription:containerspecifier:key:relativeposition:basespecifier:)
kind: init
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# init(containerClassDescription:containerSpecifier:key:relativePosition:baseSpecifier:)

*Initializer*

Invokes the super class’s [`init(containerClassDescription:containerSpecifier:key:)`](../nsscriptobjectspecifier/init(containerclassdescription_containerspecifier_key_)~ea2512.md) method and initializes the relative position and base specifier to `relPos` and `baseSpecifier`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
init(containerClassDescription classDesc: NSScriptClassDescription, containerSpecifier container: NSScriptObjectSpecifier?, key property: String, relativePosition relPos: NSRelativeSpecifier.RelativePosition, baseSpecifier: NSScriptObjectSpecifier?)
```

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)
