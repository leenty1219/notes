---
title: "setShared(_:)"
path: /documentation/foundation/nsscriptsuiteregistry/setshared(_:)
url: https://developer.apple.com/documentation/foundation/nsscriptsuiteregistry/setshared(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# setShared(_:)

*Type Method*

Sets the single, shared instance of `NSScriptSuiteRegistry` to `registry`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
class func setShared(_ registry: NSScriptSuiteRegistry)
```

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Getting and Setting the Shared Instance

- [`shared()`](shared().md) — Returns the single, shared instance of `NSScriptSuiteRegistry`, creating it first if it doesn’t exist.
