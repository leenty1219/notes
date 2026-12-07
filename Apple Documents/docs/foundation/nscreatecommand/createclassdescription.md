---
title: "createClassDescription"
path: /documentation/foundation/nscreatecommand/createclassdescription
url: https://developer.apple.com/documentation/foundation/nscreatecommand/createclassdescription
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# createClassDescription

*Instance Property*

Returns the class description for the class that is to be created.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var createClassDescription: NSScriptClassDescription { get }
```

## Return Value

The class description for the class that is to be created.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Getting information about a create command

- [`resolvedKeyDictionary`](resolvedkeydictionary.md) — Returns a dictionary that contains the properties that were specified in the `make` Apple event command that has been converted to this `NSCreateCommand` object.
