---
title: "keySpecifier"
path: /documentation/foundation/nssetcommand/keyspecifier
url: https://developer.apple.com/documentation/foundation/nssetcommand/keyspecifier
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# keySpecifier

*Instance Property*

Returns a specifier that identifies the attribute or relationship that is to be set for the receiver of the `set` AppleScript command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var keySpecifier: NSScriptObjectSpecifier { get }
```

## Return Value

A specifier that identifies the attribute or relationship that is to be set for the receiver of the `set` AppleScript command.

## See Also

### Related Documentation

- [Cocoa Scripting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/ScriptableCocoaApplications/SApps_intro/SAppsIntro.html#//apple_ref/doc/uid/TP40002164)

### Working with specifiers

- [`setReceiversSpecifier(_:)`](setreceiversspecifier(__)~0f611d.md) — Sets the receiver’s object specifier.
