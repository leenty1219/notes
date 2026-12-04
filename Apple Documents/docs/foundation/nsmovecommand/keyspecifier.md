---
title: "keySpecifier"
path: /documentation/foundation/nsmovecommand/keyspecifier
url: https://developer.apple.com/documentation/foundation/nsmovecommand/keyspecifier
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# keySpecifier

*Instance Property*

Returns a specifier for the object or objects to be moved.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var keySpecifier: NSScriptObjectSpecifier { get }
```

## Return Value

A specifier for the object or objects to be moved.

## Discussion

Note that this specifier may be different than the specifier set by [`setReceiversSpecifier(_:)`](setreceiversspecifier(__)~0f611d.md), which sets the container specifier. For example, for a command such as `move the third circle to the location of the first circle`, the receiver might identify a document (which has a list of graphics), while the key specifier identifies the particular graphic to be moved.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Working with specifiers

- [`setReceiversSpecifier(_:)`](setreceiversspecifier(__)~0f611d.md) — Sets the receiver’s object specifier.
